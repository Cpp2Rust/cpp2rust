// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::capture::{Destructible, DestructibleUnsafe};
use crate::rc::Ptr;
use crate::reference::{Const, LvalueRef, LvalueRefUnsafe};

pub trait ConstructibleFrom<Args>: Destructible {
    fn constructor(this: Ptr<Self>, args: Args);
}

pub trait ConstructibleFromUnsafe<Args>: DestructibleUnsafe {
    /// # Safety
    /// `self` is storage for an object, and `args` refer to live objects.
    unsafe fn constructor(this: *mut Self, args: Args);
}

pub trait ConvertibleTo<To: ConstructibleFrom<(Self,)>>: Sized {
    fn convert(self, to: Ptr<To>) {
        To::constructor(to, (self,))
    }
}

pub trait ConvertibleToUnsafe<To: ConstructibleFromUnsafe<(Self,)>>: Sized {
    /// # Safety
    /// `to` is storage for an object, and `self` refers to a live object.
    unsafe fn convert(self, to: *mut To) {
        unsafe { To::constructor(to, (self,)) }
    }
}

pub trait ConversionFunction<To, This = LvalueRef<Const<Self>>>: Sized {
    fn conversion_function(this: This, to: Ptr<To>);
}

pub trait ImplicitConversionFunction<To, This = LvalueRef<Const<Self>>>:
    ConversionFunction<To, This>
{
}

pub trait ConversionFunctionUnsafe<To, This = LvalueRefUnsafe<Const<Self>>>: Sized {
    /// # Safety
    /// `this` refers to a live object, and `to` is storage for an object.
    unsafe fn conversion_function(this: This, to: *mut To);
}

pub trait ImplicitConversionFunctionUnsafe<To, This = LvalueRefUnsafe<Const<Self>>>:
    ConversionFunctionUnsafe<To, This>
{
}

#[macro_export]
macro_rules! cpp_type {
    ($cpp:literal, $rust:ty) => {
        $rust
    };
}
