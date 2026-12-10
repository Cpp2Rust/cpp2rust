// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::any::TypeId;
use std::ffi::c_void;

use crate::overload::Table;
use crate::{
    AnyPtr, ArgRepr, ByteRepr, Conversions, ConversionsUnsafe, FnPtrArg, Ptr, Value,
    ZeroInitializationUnsafe as _, record_from_repr,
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

impl<A, B> Conversions for (Value<A>, Value<B>)
where
    A: Conversions + crate::ZeroInitialization,
    B: Conversions + crate::ZeroInitialization,
    (Value<A>, Value<B>): ByteRepr,
{
    fn table() -> Table<AnyPtr> {
        type Pair<A, B> = (Value<A>, Value<B>);
        fn members<A: ByteRepr + 'static, B: ByteRepr + 'static>(ptr: &AnyPtr) -> (AnyPtr, AnyPtr) {
            use crate::rc::AsPointer;
            ptr.downcast::<Pair<A, B>>()
                .with(|pair| (pair.0.as_pointer().to_any(), pair.1.as_pointer().to_any()))
        }
        Table {
            id: TypeId::of::<Pair<A, B>>(),
            name: "pair",
            arithmetic: None,
            storage: || {
                Ptr::alloc((
                    std::rc::Rc::new(std::cell::RefCell::new(A::zero_init())),
                    std::rc::Rc::new(std::cell::RefCell::new(B::zero_init())),
                ))
                .to_any()
            },
            release: |ptr| ptr.downcast::<Pair<A, B>>().delete(),
            copy: |dst, src| {
                let ((d0, d1), (s0, s1)) = (members::<A, B>(&dst), members::<A, B>(&src));
                (A::table().copy)(d0, s0);
                (B::table().copy)(d1, s1);
            },
            move_from: |dst, src| {
                let ((d0, d1), (s0, s1)) = (members::<A, B>(&dst), members::<A, B>(&src));
                (A::table().move_from)(d0, s0);
                (B::table().move_from)(d1, s1);
            },
            constructors: Vec::new(),
            conversion_functions: Vec::new(),
            qualification_of: None,
        }
    }
}

impl<A, B> ConversionsUnsafe for (A, B)
where
    A: ConversionsUnsafe + crate::ZeroInitializationUnsafe,
    B: ConversionsUnsafe + crate::ZeroInitializationUnsafe,
{
    fn table() -> Table<*mut c_void> {
        Table {
            id: TypeId::of::<(A, B)>(),
            name: "pair",
            arithmetic: None,
            storage: || Box::into_raw(Box::new(unsafe { <(A, B)>::zero_init() })).cast(),
            release: |ptr| drop(unsafe { Box::from_raw(ptr.cast::<(A, B)>()) }),
            copy: |dst, src| unsafe {
                let (dst, src) = (dst.cast::<(A, B)>(), src.cast::<(A, B)>());
                (A::table().copy)((&raw mut (*dst).0).cast(), (&raw mut (*src).0).cast());
                (B::table().copy)((&raw mut (*dst).1).cast(), (&raw mut (*src).1).cast());
            },
            move_from: |dst, src| unsafe {
                let (dst, src) = (dst.cast::<(A, B)>(), src.cast::<(A, B)>());
                (A::table().move_from)((&raw mut (*dst).0).cast(), (&raw mut (*src).0).cast());
                (B::table().move_from)((&raw mut (*dst).1).cast(), (&raw mut (*src).1).cast());
            },
            constructors: Vec::new(),
            conversion_functions: Vec::new(),
            qualification_of: None,
        }
    }
}
