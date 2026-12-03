// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::capture::{Destructible, DestructibleUnsafe};
use crate::rc::Ptr;
use crate::reference::{Const, LvalueRef, LvalueRefUnsafe, RvalueRef, RvalueRefUnsafe};
use crate::reinterpret::ByteRepr;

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

macro_rules! constructible_from_conversion_function {
    ($($to:ty),* $(,)?) => {$(
        impl<T: ByteRepr + ConversionFunction<$to>> ConstructibleFrom<(LvalueRef<Const<T>>,)> for $to {
            fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<T>>,)) {
                T::conversion_function(src, this.clone())
            }
        }

        impl<T: ByteRepr + ConversionFunction<$to>> ConstructibleFrom<(RvalueRef<T>,)> for $to {
            fn constructor(this: Ptr<Self>, (src,): (RvalueRef<T>,)) {
                T::conversion_function(LvalueRef::bind(src.as_pointer()), this.clone())
            }
        }

        impl<T: ByteRepr + ImplicitConversionFunction<$to>> ConvertibleTo<$to> for LvalueRef<Const<T>> {}

        impl<T: ByteRepr + ImplicitConversionFunction<$to>> ConvertibleTo<$to> for RvalueRef<T> {}

        impl<T: ConversionFunctionUnsafe<$to>> ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<T>>,)> for $to {
            unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<T>>,)) {
                unsafe { T::conversion_function(src, this) }
            }
        }

        impl<T: ConversionFunctionUnsafe<$to>> ConstructibleFromUnsafe<(RvalueRefUnsafe<T>,)> for $to {
            unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<T>,)) {
                unsafe { T::conversion_function(LvalueRefUnsafe::bind(src.as_ptr()), this) }
            }
        }

        impl<T: ImplicitConversionFunctionUnsafe<$to>> ConvertibleToUnsafe<$to> for LvalueRefUnsafe<Const<T>> {}

        impl<T: ImplicitConversionFunctionUnsafe<$to>> ConvertibleToUnsafe<$to> for RvalueRefUnsafe<T> {}
    )*};
}

constructible_from_conversion_function!(
    bool, i8, u8, i16, u16, i32, u32, i64, u64, i128, u128, isize, usize, f32, f64,
);

macro_rules! arithmetic_conversion {
    ($from:ty => $($to:ty),* ; |$value:ident| $convert:expr) => {$(
        impl ConversionFunction<$to> for $from {
            fn conversion_function(this: LvalueRef<Const<Self>>, to: Ptr<$to>) {
                let $value = this.as_pointer().read();
                to.write($convert);
            }
        }

        impl ImplicitConversionFunction<$to> for $from {}

        impl ConversionFunctionUnsafe<$to> for $from {
            unsafe fn conversion_function(this: LvalueRefUnsafe<Const<Self>>, to: *mut $to) {
                let $value = unsafe { *this.as_const_ptr() };
                unsafe { to.write($convert) };
            }
        }

        impl ImplicitConversionFunctionUnsafe<$to> for $from {}
    )*};
}

macro_rules! arithmetic_conversions {
    ($($from:ty),* $(,)?) => {$(
        arithmetic_conversion!($from => i8, u8, i16, u16, i32, u32, i64, u64, i128, u128, isize, usize, f32, f64; |value| value as _);
        arithmetic_conversion!($from => bool; |value| value != (0 as $from));
    )*};
}

arithmetic_conversions!(
    i8, u8, i16, u16, i32, u32, i64, u64, i128, u128, isize, usize, f32, f64
);

arithmetic_conversion!(bool => i8, u8, i16, u16, i32, u32, i64, u64, i128, u128, isize, usize, bool; |value| value as _);
arithmetic_conversion!(bool => f32, f64; |value| value as u8 as _);

#[macro_export]
macro_rules! cpp_type {
    ($cpp:literal, $rust:ty) => {
        $rust
    };
}
