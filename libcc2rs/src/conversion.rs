// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::mem::MaybeUninit;
use std::rc::Rc;

use crate::capture::{Destructible, DestructibleUnsafe};
use crate::initialization::ZeroInitialization;
use crate::object::storage;
use crate::rc::{AsPointer, Ptr, Value};
use crate::reference::{
    Const, Cv, CvUnsafe, LvalueRef, LvalueRefUnsafe, ParameterObject, ParameterObjectUnsafe,
    RvalueRef, RvalueRefUnsafe,
};
use crate::reinterpret::ByteRepr;

// [meta.unary.prop]/9: `T::construct(this, (args,...))` direct-initializes
// the object that `this` points to from `args`.
pub trait Constructor<Args>: ByteRepr + Sized {
    fn construct(this: Ptr<Self>, args: Args);
}

pub trait ConstructorUnsafe<Args>: Sized {
    /// # Safety
    /// `this` is storage for an object, and `args` refer to live objects.
    unsafe fn construct(this: *mut Self, args: Args);
}

// [concept.constructible]: destructible<T> && is_constructible_v<T, Args...>.
pub trait ConstructibleFrom<Args, O>: Destructible {
    fn construct_from(p: Ptr<Self>, args: Args);
}

pub trait ConstructibleFromUnsafe<Args, O>: DestructibleUnsafe {
    /// # Safety
    /// `p` is storage for an object, and `args` refer to live objects.
    unsafe fn construct_from(p: *mut Self, args: Args);
}

// The arguments may be the object that they construct.
impl<T: Destructible + ByteRepr> ConstructibleFrom<T, ()> for T {
    fn construct_from(p: Ptr<T>, object: T) {
        p.write(object)
    }
}

impl<T: DestructibleUnsafe> ConstructibleFromUnsafe<T, ()> for T {
    unsafe fn construct_from(p: *mut T, object: T) {
        unsafe { p.write(object) }
    }
}

// Tells apart arguments of C++ types that are the same type in Rust, but that
// select different constructors.
pub struct OverloadMarker<const N: usize>;

// [concept.assignable]: `{ lhs = std::forward<Rhs>(rhs) } -> same_as<T &>`.
// `T::assign_from(this, rhs)` assigns `rhs` to the object that `this` refers
// to, and returns `this`.
pub trait AssignableFrom<Rhs>: ByteRepr + Sized {
    fn assign_from(this: LvalueRef<Self>, rhs: Rhs) -> LvalueRef<Self>;
}

pub trait AssignableFromUnsafe<Rhs>: Sized {
    /// # Safety
    /// `this` and `rhs` refer to live objects.
    unsafe fn assign_from(this: LvalueRefUnsafe<Self>, rhs: Rhs) -> LvalueRefUnsafe<Self>;
}

// [concept.convertible]: `From::convert(to, from)` copy-initializes the
// object that `to` points to from the xvalue `from`.
pub trait ConvertibleTo<To>: ByteRepr + Sized {
    fn convert(to: Ptr<To>, from: RvalueRef<Self>);
}

pub trait ConvertibleToUnsafe<To>: Sized {
    /// # Safety
    /// `to` is storage for an object, and `from` refers to a live object.
    unsafe fn convert(to: *mut To, from: RvalueRefUnsafe<Self>);
}

// [class.conv.fct], [dcl.init.general]/16.6.3: `From::convert(to, from)`
// direct-initializes the scalar that `to` points to from the xvalue `from`,
// which calls a conversion function of a class, an explicit one too.
pub trait ConversionFunction<To>: ByteRepr + Sized {
    fn convert(to: Ptr<To>, from: RvalueRef<Self>);
}

pub trait ConversionFunctionUnsafe<To>: Sized {
    /// # Safety
    /// `to` is storage for an object, and `from` refers to a live object.
    unsafe fn convert(to: *mut To, from: RvalueRefUnsafe<Self>);
}

// [dcl.init.general]/16.9: a scalar is direct-initialized from a scalar as
// it is copy-initialized.
macro_rules! scalar_conversion_functions {
    (refcount: $(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param,)* To> ConversionFunction<To> for $ty
        where
            $ty: ConvertibleTo<To>,
        {
            #[inline]
            fn convert(to: Ptr<To>, from: RvalueRef<Self>) {
                <$ty as ConvertibleTo<To>>::convert(to, from);
            }
        }
    )*};
    (unsafe: $(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param,)* To> ConversionFunctionUnsafe<To> for $ty
        where
            $ty: ConvertibleToUnsafe<To>,
        {
            #[inline]
            unsafe fn convert(to: *mut To, from: RvalueRefUnsafe<Self>) {
                unsafe { <$ty as ConvertibleToUnsafe<To>>::convert(to, from) }
            }
        }
    )*};
}

scalar_conversion_functions!(
    refcount: <> bool, <> i8, <> i16, <> i32, <> i64, <> isize, <> u8, <> u16, <> u32,
    <> u64, <> usize, <> f32, <> f64, <T> Ptr<T>,
);
scalar_conversion_functions!(
    unsafe: <> bool, <> i8, <> i16, <> i32, <> i64, <> isize, <> u8, <> u16, <> u32,
    <> u64, <> usize, <> f32, <> f64, <T> *mut T, <T> *const T,
);

// [concept.booleantestable]
pub trait BooleanTestable: ConvertibleTo<bool> {}

impl<T: ConvertibleTo<bool>> BooleanTestable for T {}

pub trait BooleanTestableUnsafe: ConvertibleToUnsafe<bool> {}

impl<T: ConvertibleToUnsafe<bool>> BooleanTestableUnsafe for T {}

macro_rules! convertible_to {
    ($from:ty, $to:ty, |$value:ident| $convert:expr) => {
        impl ConvertibleTo<$to> for $from {
            #[inline]
            fn convert(to: Ptr<$to>, from: RvalueRef<Self>) {
                let $value = from.as_pointer().read();
                to.write($convert);
            }
        }

        impl ConvertibleToUnsafe<$to> for $from {
            #[inline]
            unsafe fn convert(to: *mut $to, from: RvalueRefUnsafe<Self>) {
                unsafe {
                    let $value = *from.as_ptr();
                    to.write($convert);
                }
            }
        }
    };
}

// [conv.integral], [conv.double], [conv.fpint], [conv.bool]
macro_rules! arithmetic_conversions {
    ($($from:ty),*) => {$(
        arithmetic_conversions!(@to $from; i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64);
        convertible_to!($from, bool, |value| value != 0 as $from);
        convertible_to!(bool, $from, |value| value as u8 as $from);
    )*};
    (@to $from:ty; $($to:ty),*) => {$(
        convertible_to!($from, $to, |value| value as $to);
    )*};
}

arithmetic_conversions!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64);

convertible_to!(bool, bool, |value| value);

// [conv.bool]: a null pointer converts to false.
impl<T: ByteRepr> ConvertibleTo<bool> for Ptr<T>
where
    Ptr<T>: ByteRepr,
{
    #[inline]
    fn convert(to: Ptr<bool>, from: RvalueRef<Self>) {
        to.write(!from.as_pointer().with(|ptr| ptr.is_null()));
    }
}

impl<T> ConvertibleToUnsafe<bool> for *mut T {
    #[inline]
    unsafe fn convert(to: *mut bool, from: RvalueRefUnsafe<Self>) {
        unsafe { to.write(!(*from.as_ptr()).is_null()) }
    }
}

impl<T> ConvertibleToUnsafe<bool> for *const T {
    #[inline]
    unsafe fn convert(to: *mut bool, from: RvalueRefUnsafe<Self>) {
        unsafe { to.write(!(*from.as_ptr()).is_null()) }
    }
}

// [conv.ptr], [conv.qual]: a pointer converts to a pointer to the same,
// or to a more cv-qualified, type.
impl<T> ConvertibleTo<Ptr<T>> for Ptr<T>
where
    Ptr<T>: ByteRepr,
{
    #[inline]
    fn convert(to: Ptr<Ptr<T>>, from: RvalueRef<Self>) {
        to.write(from.as_pointer().with(Ptr::clone));
    }
}

impl<T> ConvertibleToUnsafe<*mut T> for *mut T {
    #[inline]
    unsafe fn convert(to: *mut *mut T, from: RvalueRefUnsafe<Self>) {
        unsafe { to.write(*from.as_ptr()) }
    }
}

impl<T> ConvertibleToUnsafe<*const T> for *mut T {
    #[inline]
    unsafe fn convert(to: *mut *const T, from: RvalueRefUnsafe<Self>) {
        unsafe { to.write(*from.as_ptr()) }
    }
}

impl<T> ConvertibleToUnsafe<*const T> for *const T {
    #[inline]
    unsafe fn convert(to: *mut *const T, from: RvalueRefUnsafe<Self>) {
        unsafe { to.write(*from.as_ptr()) }
    }
}

// [dcl.init.general]/16.9, [expr.assign]/3: a scalar is initialized from, and
// assigned, the value of its initializer converted to its type.
// [conv.lval], [over.match.copy]: a reference converts as the object that it
// refers to.
macro_rules! reference_conversions {
    (refcount: $(<$($param:ident),*> $to:ty),* $(,)?) => {$(
        reference_conversions!(@refcount LvalueRef, <$($param),*> $to);
        reference_conversions!(@refcount RvalueRef, <$($param),*> $to);
    )*};
    (unsafe: $(<$($param:ident),*> $to:ty),* $(,)?) => {$(
        reference_conversions!(@unsafe LvalueRefUnsafe, <$($param),*> $to);
        reference_conversions!(@unsafe RvalueRefUnsafe, <$($param),*> $to);
    )*};
    (@refcount $reference:ident, <$($param:ident),*> $to:ty) => {
        impl<$($param,)* M: Cv + 'static> ConvertibleTo<$to> for $reference<M>
        where
            M::Object: ConvertibleTo<$to>,
        {
            #[inline]
            fn convert(to: Ptr<$to>, from: RvalueRef<Self>) {
                let reference = from.as_pointer().with($reference::clone);
                <M::Object as ConvertibleTo<$to>>::convert(
                    to,
                    RvalueRef::bind(reference.const_cast()),
                );
            }
        }
    };
    (@unsafe $reference:ident, <$($param:ident),*> $to:ty) => {
        impl<$($param,)* M: CvUnsafe> ConvertibleToUnsafe<$to> for $reference<M>
        where
            M::Object: ConvertibleToUnsafe<$to>,
        {
            #[inline]
            unsafe fn convert(to: *mut $to, from: RvalueRefUnsafe<Self>) {
                unsafe {
                    let reference = *from.as_ptr();
                    <M::Object as ConvertibleToUnsafe<$to>>::convert(
                        to,
                        RvalueRefUnsafe::bind(reference.as_ptr().cast::<M::Object>()),
                    )
                }
            }
        }
    };
}

reference_conversions!(
    refcount: <> bool, <> i8, <> i16, <> i32, <> i64, <> isize, <> u8, <> u16, <> u32, <> u64,
    <> usize, <> f32, <> f64, <T> Ptr<T>,
);
reference_conversions!(
    unsafe: <> bool, <> i8, <> i16, <> i32, <> i64, <> isize, <> u8, <> u16, <> u32, <> u64,
    <> usize, <> f32, <> f64, <T> *mut T, <T> *const T,
);

// [dcl.init.ref]/5.1: a reference to T, or to const T, binds to an lvalue of
// type T.
impl<T: Cv + 'static> ConvertibleTo<LvalueRef<T>> for LvalueRef<T> {
    #[inline]
    fn convert(to: Ptr<LvalueRef<T>>, from: RvalueRef<Self>) {
        to.write(from.as_pointer().with(LvalueRef::clone));
    }
}

impl<T: Cv + 'static> ConvertibleTo<LvalueRef<Const<T>>> for LvalueRef<T> {
    #[inline]
    fn convert(to: Ptr<LvalueRef<Const<T>>>, from: RvalueRef<Self>) {
        to.write(LvalueRef::bind(
            from.as_pointer().with(LvalueRef::const_cast),
        ));
    }
}

impl<T> ConvertibleToUnsafe<LvalueRefUnsafe<T>> for LvalueRefUnsafe<T> {
    #[inline]
    unsafe fn convert(to: *mut LvalueRefUnsafe<T>, from: RvalueRefUnsafe<Self>) {
        unsafe { to.write(*from.as_ptr()) }
    }
}

impl<T> ConvertibleToUnsafe<LvalueRefUnsafe<Const<T>>> for LvalueRefUnsafe<T> {
    #[inline]
    unsafe fn convert(to: *mut LvalueRefUnsafe<Const<T>>, from: RvalueRefUnsafe<Self>) {
        unsafe { to.write(LvalueRefUnsafe::bind((*from.as_ptr()).as_ptr())) }
    }
}

// [expr.call]/7: a parameter of class type is an object, copy-initialized
// from the argument, that the parameter object refers to.
impl<M: Cv + 'static, T: ByteRepr + ZeroInitialization> ConvertibleTo<ParameterObject<T>>
    for LvalueRef<M>
where
    LvalueRef<M>: ConvertibleTo<T>,
{
    #[inline]
    fn convert(to: Ptr<ParameterObject<T>>, from: RvalueRef<Self>) {
        let object: Value<T> = storage::<T>();
        <LvalueRef<M> as ConvertibleTo<T>>::convert(object.as_pointer(), from);
        to.write(ParameterObject::bind(object.as_pointer()));
    }
}

impl<M: CvUnsafe, T> ConvertibleToUnsafe<ParameterObjectUnsafe<T>> for LvalueRefUnsafe<M>
where
    LvalueRefUnsafe<M>: ConvertibleToUnsafe<T>,
{
    #[inline]
    unsafe fn convert(to: *mut ParameterObjectUnsafe<T>, from: RvalueRefUnsafe<Self>) {
        let object: *mut T = Box::into_raw(Box::new(MaybeUninit::<T>::uninit())).cast();
        unsafe {
            <LvalueRefUnsafe<M> as ConvertibleToUnsafe<T>>::convert(object, from);
            to.write(ParameterObjectUnsafe::bind(object));
        }
    }
}

macro_rules! scalar_requirements {
    (refcount: $(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        scalar_requirements!(@refcount <$($param),*> $ty, LvalueRef);
        scalar_requirements!(@refcount <$($param),*> $ty, RvalueRef);
    )*};
    (unsafe: $(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        scalar_requirements!(@unsafe <$($param),*> $ty, LvalueRefUnsafe);
        scalar_requirements!(@unsafe <$($param),*> $ty, RvalueRefUnsafe);
    )*};
    (@refcount <$($param:ident),*> $ty:ty, $reference:ident) => {
        impl<$($param,)* M: Cv> Constructor<($reference<M>,)> for $ty
        where
            $ty: ByteRepr,
            M::Object: ConversionFunction<$ty>,
        {
            #[inline]
            fn construct(this: Ptr<Self>, (from,): ($reference<M>,)) {
                <M::Object as ConversionFunction<$ty>>::convert(this, RvalueRef::bind(from.const_cast()));
            }
        }

        impl<$($param,)* M: Cv> AssignableFrom<$reference<M>> for $ty
        where
            $ty: ByteRepr,
            M::Object: ConvertibleTo<$ty>,
        {
            #[inline]
            fn assign_from(this: LvalueRef<Self>, rhs: $reference<M>) -> LvalueRef<Self> {
                <M::Object as ConvertibleTo<$ty>>::convert(
                    this.as_pointer(),
                    RvalueRef::bind(rhs.const_cast()),
                );
                this
            }
        }
    };
    (@unsafe <$($param:ident),*> $ty:ty, $reference:ident) => {
        impl<$($param,)* M: CvUnsafe> ConstructorUnsafe<($reference<M>,)> for $ty
        where
            M::Object: ConversionFunctionUnsafe<$ty>,
        {
            #[inline]
            unsafe fn construct(this: *mut Self, (from,): ($reference<M>,)) {
                unsafe {
                    <M::Object as ConversionFunctionUnsafe<$ty>>::convert(
                        this,
                        RvalueRefUnsafe::bind(from.as_ptr().cast::<M::Object>()),
                    )
                }
            }
        }

        impl<$($param,)* M: CvUnsafe> AssignableFromUnsafe<$reference<M>> for $ty
        where
            M::Object: ConvertibleToUnsafe<$ty>,
        {
            #[inline]
            unsafe fn assign_from(this: LvalueRefUnsafe<Self>, rhs: $reference<M>) -> LvalueRefUnsafe<Self> {
                unsafe {
                    <M::Object as ConvertibleToUnsafe<$ty>>::convert(
                        this.as_ptr(),
                        RvalueRefUnsafe::bind(rhs.as_ptr().cast::<M::Object>()),
                    )
                };
                this
            }
        }
    };
}

macro_rules! arithmetic_requirements {
    ($($ty:ty),*) => {
        scalar_requirements!(refcount: $(<> $ty),*);
        scalar_requirements!(unsafe: $(<> $ty),*);
    };
}

arithmetic_requirements!(
    bool, i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64
);
scalar_requirements!(refcount: <T> Ptr<T>);
scalar_requirements!(unsafe: <T> *mut T, <T> *const T);

// [expr.call]/7: a parameter is copy-initialized from its argument.
pub(crate) fn copy_initialize<A: ConvertibleTo<P>, P: ByteRepr + ZeroInitialization>(arg: A) -> P {
    let object: Value<P> = storage::<P>();
    let arg: Value<A> = Rc::new(RefCell::new(arg));
    A::convert(object.as_pointer(), RvalueRef::bind(arg.as_pointer()));
    object.replace(P::zero_init())
}

pub(crate) unsafe fn copy_initialize_unsafe<A: ConvertibleToUnsafe<P>, P>(mut arg: A) -> P {
    let mut object = MaybeUninit::<P>::uninit();
    unsafe {
        A::convert(object.as_mut_ptr(), RvalueRefUnsafe::bind(&raw mut arg));
        object.assume_init()
    }
}
