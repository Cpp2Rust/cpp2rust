// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::rc::Ptr;
use crate::reference::{
    Const, Cv, CvUnsafe, LvalueRef, LvalueRefUnsafe, RvalueRef, RvalueRefUnsafe, Volatile,
};
use crate::reinterpret::ByteRepr;

// [meta.help]
pub trait BoolConstant {
    type Negation: BoolConstant;
    type Conjunction<B: BoolConstant>: BoolConstant;
    type Disjunction<B: BoolConstant>: BoolConstant;
    type Conditional<X, Y>;

    fn conditional<X, Y>(x: impl FnOnce() -> X, y: impl FnOnce() -> Y) -> Self::Conditional<X, Y>;
}

pub struct TrueType;

pub struct FalseType;

impl BoolConstant for TrueType {
    type Negation = FalseType;
    type Conjunction<B: BoolConstant> = B;
    type Disjunction<B: BoolConstant> = TrueType;
    type Conditional<X, Y> = X;

    fn conditional<X, Y>(x: impl FnOnce() -> X, _y: impl FnOnce() -> Y) -> X {
        x()
    }
}

impl BoolConstant for FalseType {
    type Negation = TrueType;
    type Conjunction<B: BoolConstant> = FalseType;
    type Disjunction<B: BoolConstant> = B;
    type Conditional<X, Y> = Y;

    fn conditional<X, Y>(_x: impl FnOnce() -> X, y: impl FnOnce() -> Y) -> Y {
        y()
    }
}

// [meta.logical]
pub type Negation<B> = <B as BoolConstant>::Negation;

pub type Conjunction<A, B> = <A as BoolConstant>::Conjunction<B>;

pub type Disjunction<A, B> = <A as BoolConstant>::Disjunction<B>;

// [meta.trans.other]
pub type Conditional<B, X, Y> = <B as BoolConstant>::Conditional<X, Y>;

pub trait Decay {
    type Type;
}

pub type DecayT<T> = <T as Decay>::Type;

// [meta.unary.prop]
pub trait IsNothrowMoveConstructible {
    type Type: BoolConstant;
}

pub trait IsCopyConstructible {
    type Type: BoolConstant;
}

// [cmp.concept]: whether the type models three_way_comparable.
pub trait IsThreeWayComparable {
    type Type: BoolConstant;
}

// [basic.types.general]
macro_rules! impl_bool_trait {
    ($trait:ident = $value:ty; $([$($param:tt)*] $ty:ty),* $(,)?) => {$(
        impl<$($param)*> $trait for $ty {
            type Type = $value;
        }
    )*};
}

macro_rules! scalar_types {
    ($m:ident!($($args:tt)*)) => {
        $m!(
            $($args)*;
            [] bool,
            [] char,
            [] i8,
            [] i16,
            [] i32,
            [] i64,
            [] i128,
            [] isize,
            [] u8,
            [] u16,
            [] u32,
            [] u64,
            [] u128,
            [] usize,
            [] f32,
            [] f64,
            [T: ?Sized] *const T,
            [T: ?Sized] *mut T,
            [T: crate::ByteRepr] crate::Ptr<T>,
            [T: crate::fn_ptr::FnSig] crate::FnPtr<T>,
        );
    };
}

scalar_types!(impl_bool_trait!(IsNothrowMoveConstructible = TrueType));

scalar_types!(impl_bool_trait!(IsCopyConstructible = TrueType));

scalar_types!(impl_bool_trait!(IsThreeWayComparable = TrueType));

macro_rules! impl_decay {
    ($($([$($param:tt)*] $ty:ty => $decayed:ty),+ $(,)?)?; $($([$($self_param:tt)*] $self_ty:ty),+ $(,)?)?) => {
        $($(impl<$($param)*> Decay for $ty {
            type Type = $decayed;
        })+)?
        $($(impl<$($self_param)*> Decay for $self_ty {
            type Type = $self_ty;
        })+)?
    };
}

scalar_types!(impl_decay!());

impl_decay!(
    [T: Decay] Const<T> => T::Type,
    [T: Decay] Volatile<T> => T::Type,
    [T: Cv<Object: Decay>] LvalueRef<T> => DecayT<T::Object>,
    [T: Cv<Object: Decay>] RvalueRef<T> => DecayT<T::Object>,
    [T: CvUnsafe<Object: Decay>] LvalueRefUnsafe<T> => DecayT<T::Object>,
    [T: CvUnsafe<Object: Decay>] RvalueRefUnsafe<T> => DecayT<T::Object>,
    [T] Box<[T]> => Ptr<T>,
    [T, const N: usize] [T; N] => *mut T;
);

// [array.overview]
impl<T: IsNothrowMoveConstructible, const N: usize> IsNothrowMoveConstructible for [T; N] {
    type Type = T::Type;
}

impl<T: IsCopyConstructible, const N: usize> IsCopyConstructible for [T; N] {
    type Type = T::Type;
}

impl<T: IsNothrowMoveConstructible> IsNothrowMoveConstructible for Box<[T]> {
    type Type = T::Type;
}

impl<T: IsCopyConstructible> IsCopyConstructible for Box<[T]> {
    type Type = T::Type;
}

// [forward]
type MoveIfNoexceptCopies<T> = Conjunction<
    Negation<<T as IsNothrowMoveConstructible>::Type>,
    <T as IsCopyConstructible>::Type,
>;

pub type MoveIfNoexceptType<T> =
    Conditional<MoveIfNoexceptCopies<T>, LvalueRef<Const<T>>, RvalueRef<T>>;

pub type MoveIfNoexceptTypeUnsafe<T> =
    Conditional<MoveIfNoexceptCopies<T>, LvalueRefUnsafe<Const<T>>, RvalueRefUnsafe<T>>;

pub fn move_if_noexcept<T: ByteRepr + IsNothrowMoveConstructible + IsCopyConstructible>(
    src: LvalueRef<T>,
) -> MoveIfNoexceptType<T> {
    let ptr = src.as_pointer();
    <MoveIfNoexceptCopies<T> as BoolConstant>::conditional(
        || LvalueRef::bind(ptr.clone()),
        || RvalueRef::bind(ptr.clone()),
    )
}

pub fn move_if_noexcept_unsafe<T: IsNothrowMoveConstructible + IsCopyConstructible>(
    src: LvalueRefUnsafe<T>,
) -> MoveIfNoexceptTypeUnsafe<T> {
    let ptr = src.as_ptr();
    <MoveIfNoexceptCopies<T> as BoolConstant>::conditional(
        || LvalueRefUnsafe::bind(ptr),
        || RvalueRefUnsafe::bind(ptr),
    )
}
