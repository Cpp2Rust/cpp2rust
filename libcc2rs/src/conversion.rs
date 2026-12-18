// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::rc::Ptr;
use crate::reinterpret::ByteRepr;

pub trait Constructor<Args>: ByteRepr + Sized {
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
// `std::declval` gives.
// These traits have no impls, and their methods are never called.

// std::constructible_from<T, Args...>: `T::construct(this, (args,...))`
// direct-initializes the object that `this` points to from `args`.
pub trait ConstructibleFrom<Args>: ByteRepr + Sized {
    fn construct(this: Ptr<Self>, args: Args);
}

pub trait ConstructibleFromUnsafe<Args>: Sized {
    /// # Safety
    /// `this` is storage for an object, and `args` refer to live objects.
    unsafe fn construct(this: *mut Self, args: Args);
}

// std::assignable_from<T &, Rhs>: `T::assign_from(this, rhs)` assigns `rhs`
// to the object that `this` points to.
pub trait AssignableFrom<Rhs>: ByteRepr + Sized {
    fn assign_from(this: Ptr<Self>, rhs: Rhs);
}

pub trait AssignableFromUnsafe<Rhs>: Sized {
    /// # Safety
    /// `this` points to a live object, and `rhs` refers to one.
    unsafe fn assign_from(this: *mut Self, rhs: Rhs);
}

#[macro_export]
macro_rules! cpp_type {
    ($cpp:literal, $rust:ty) => {
        $rust
    };
}
