// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ArgRepr, AsPointer, AssignableFrom, AssignableFromUnsafe, ByteRepr, Const,
    ConstReferenceBinding, Constructor, ConstructorUnsafe, FnPtrArg, LvalueRef, LvalueRefUnsafe,
    Ptr, ReferenceBinding, RvalueRef, RvalueRefUnsafe, Value, record_from_repr,
};

pub trait TupleElement<const N: usize> {
    type Type;

    fn element(&self) -> &Self::Type;

    fn element_mut(&mut self) -> &mut Self::Type;
}

pub trait TupleGet {
    fn get<const N: usize>(&self) -> &<Self as TupleElement<N>>::Type
    where
        Self: TupleElement<N>,
    {
        TupleElement::<N>::element(self)
    }

    fn get_mut<const N: usize>(&mut self) -> &mut <Self as TupleElement<N>>::Type
    where
        Self: TupleElement<N>,
    {
        TupleElement::<N>::element_mut(self)
    }
}

pub trait TupleElementValue<const N: usize>: TupleElement<N> {
    type Values;

    fn value(values: &Self::Values) -> &Value<Self::Type>;
}

pub trait ValueTupleGet {
    type Plain;

    fn get_value<const N: usize>(&self) -> &Value<<Self::Plain as TupleElement<N>>::Type>
    where
        Self::Plain: TupleElementValue<N, Values = Self>,
    {
        <Self::Plain as TupleElementValue<N>>::value(self)
    }
}

macro_rules! impl_tuple_get {
    (@element ($($t:ident),+) $n:tt $element:ident) => {
        impl<$($t),+> TupleElement<$n> for ($($t,)+) {
            type Type = $element;

            fn element(&self) -> &$element {
                &self.$n
            }

            fn element_mut(&mut self) -> &mut $element {
                &mut self.$n
            }
        }

        impl<$($t),+> TupleElementValue<$n> for ($($t,)+) {
            type Values = ($(Value<$t>,)+);

            fn value(values: &Self::Values) -> &Value<$element> {
                &values.$n
            }
        }
    };
    ($tuple:tt; $($n:tt $element:ident),+) => {
        impl<$($element),+> TupleGet for ($($element,)+) {}
        impl<$($element),+> ValueTupleGet for ($(Value<$element>,)+) {
            type Plain = ($($element,)+);
        }
        $(impl_tuple_get!(@element $tuple $n $element);)+
    };
}

impl_tuple_get!((T0, T1); 0 T0, 1 T1);

impl<A: ByteRepr, B: ByteRepr> ByteRepr for (A, B) {}

impl<A, B> crate::Decay for (A, B) {
    type Type = Self;
}

impl<A: crate::IsNothrowMoveConstructible, B: crate::IsNothrowMoveConstructible>
    crate::IsNothrowMoveConstructible for (A, B)
{
    type Type = crate::Conjunction<A::Type, B::Type>;
}

impl<A: crate::IsCopyConstructible, B: crate::IsCopyConstructible> crate::IsCopyConstructible
    for (A, B)
{
    type Type = crate::Conjunction<A::Type, B::Type>;
}

impl<A: 'static, B: 'static> FnPtrArg for (A, B) {
    #[inline]
    fn to_repr(self) -> ArgRepr {
        ArgRepr::Record(Box::new(self))
    }
    fn from_repr(r: ArgRepr) -> Self {
        record_from_repr(r)
    }
}

// [pairs.pair]: a pair is initialized from, and assigned, a pair memberwise,
// with the value category and the constness of the other pair.
macro_rules! pair_requirements {
    ($($reference:ident, $cv:ident, $bind:ident;)*) => {$(
        impl<A, B, U1, U2> Constructor<($reference<pair_requirements!(@cv $cv, (Value<U1>, Value<U2>))>,)>
            for (Value<A>, Value<B>)
        where
            A: Constructor<($reference<pair_requirements!(@cv $cv, U1)>,)> + ByteRepr,
            B: Constructor<($reference<pair_requirements!(@cv $cv, U2)>,)> + ByteRepr,
            U1: ByteRepr,
            U2: ByteRepr,
        {
            fn construct(
                this: Ptr<Self>,
                (from,): ($reference<pair_requirements!(@cv $cv, (Value<U1>, Value<U2>))>,),
            ) {
                let from = from.as_pointer();
                A::construct(this.with(|p| p.0.as_pointer()), (from.with(|p| p.0.as_pointer()).$bind(),));
                B::construct(this.with(|p| p.1.as_pointer()), (from.with(|p| p.1.as_pointer()).$bind(),));
            }
        }

        impl<A, B, U1, U2> AssignableFrom<$reference<pair_requirements!(@cv $cv, (Value<U1>, Value<U2>))>>
            for (Value<A>, Value<B>)
        where
            A: AssignableFrom<$reference<pair_requirements!(@cv $cv, U1)>>,
            B: AssignableFrom<$reference<pair_requirements!(@cv $cv, U2)>>,
            U1: ByteRepr,
            U2: ByteRepr,
            (Value<A>, Value<B>): ByteRepr,
        {
            fn assign_from(
                this: LvalueRef<Self>,
                rhs: $reference<pair_requirements!(@cv $cv, (Value<U1>, Value<U2>))>,
            ) -> LvalueRef<Self> {
                let lhs = this.as_pointer();
                let rhs = rhs.as_pointer();
                A::assign_from(lhs.with(|p| p.0.as_pointer()).bind_lvalue(), rhs.with(|p| p.0.as_pointer()).$bind());
                B::assign_from(lhs.with(|p| p.1.as_pointer()).bind_lvalue(), rhs.with(|p| p.1.as_pointer()).$bind());
                this
            }
        }
    )*};
    (@cv mutable, $ty:ty) => { $ty };
    (@cv constant, $ty:ty) => { Const<$ty> };
}

pair_requirements!(
    LvalueRef, mutable, bind_lvalue;
    LvalueRef, constant, bind_lvalue_const;
    RvalueRef, mutable, bind_rvalue;
    RvalueRef, constant, bind_rvalue_const;
);

macro_rules! pair_requirements_unsafe {
    ($($reference:ident, $cv:ident, $raw:ident, $bind:ident;)*) => {$(
        impl<A, B, U1, U2> ConstructorUnsafe<($reference<pair_requirements!(@cv $cv, (U1, U2))>,)>
            for (A, B)
        where
            A: ConstructorUnsafe<($reference<pair_requirements!(@cv $cv, U1)>,)>,
            B: ConstructorUnsafe<($reference<pair_requirements!(@cv $cv, U2)>,)>,
        {
            unsafe fn construct(
                this: *mut Self,
                (from,): ($reference<pair_requirements!(@cv $cv, (U1, U2))>,),
            ) {
                let from = from.as_ptr().cast::<(U1, U2)>();
                unsafe {
                    A::construct(&raw mut (*this).0, ((&raw $raw (*from).0).$bind(),));
                    B::construct(&raw mut (*this).1, ((&raw $raw (*from).1).$bind(),));
                }
            }
        }

        impl<A, B, U1, U2> AssignableFromUnsafe<$reference<pair_requirements!(@cv $cv, (U1, U2))>>
            for (A, B)
        where
            A: AssignableFromUnsafe<$reference<pair_requirements!(@cv $cv, U1)>>,
            B: AssignableFromUnsafe<$reference<pair_requirements!(@cv $cv, U2)>>,
        {
            unsafe fn assign_from(
                this: LvalueRefUnsafe<Self>,
                rhs: $reference<pair_requirements!(@cv $cv, (U1, U2))>,
            ) -> LvalueRefUnsafe<Self> {
                let lhs = this.as_ptr();
                let rhs = rhs.as_ptr().cast::<(U1, U2)>();
                unsafe {
                    A::assign_from((&raw mut (*lhs).0).bind_lvalue(), (&raw $raw (*rhs).0).$bind());
                    B::assign_from((&raw mut (*lhs).1).bind_lvalue(), (&raw $raw (*rhs).1).$bind());
                }
                this
            }
        }
    )*};
}

pair_requirements_unsafe!(
    LvalueRefUnsafe, mutable, mut, bind_lvalue;
    LvalueRefUnsafe, constant, const, bind_lvalue_const;
    RvalueRefUnsafe, mutable, mut, bind_rvalue;
    RvalueRefUnsafe, constant, const, bind_rvalue_const;
);
