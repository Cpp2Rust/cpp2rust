// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::mem::MaybeUninit;
use std::rc::Rc;

use crate::conversion::{
    BooleanTestable, BooleanTestableUnsafe, ConvertibleTo, ConvertibleToUnsafe,
};
use crate::initialization::ZeroInitialization;
use crate::object::storage;
use crate::rc::{AsPointer, Value};
use crate::reference::{LvalueRef, LvalueRefUnsafe, RvalueRef, RvalueRefUnsafe};
use crate::reinterpret::ByteRepr;

// [func.require]: `F::invoke(f, (args,...))` is INVOKE(f, args...).
pub trait Invocable<Args>: ByteRepr + Sized {
    type InvocableResult;

    fn invoke(this: LvalueRef<Self>, args: Args) -> Self::InvocableResult;
}

pub trait InvocableUnsafe<Args>: Sized {
    type InvocableResult;

    /// # Safety
    /// `this` and `args` refer to live objects.
    unsafe fn invoke(this: LvalueRefUnsafe<Self>, args: Args) -> Self::InvocableResult;
}

// [algorithms.requirements]/6: Predicate, `pred(*first)` converts to bool.
pub trait Predicate<A>: Invocable<(A,), InvocableResult: BooleanTestable> {}

impl<F: Invocable<(A,), InvocableResult: BooleanTestable>, A> Predicate<A> for F {}

// [algorithms.requirements]/7: BinaryPredicate, `binary_pred(*first1, *first2)`
// converts to bool.
pub trait BinaryPredicate<A1, A2>: Invocable<(A1, A2), InvocableResult: BooleanTestable> {}

impl<F: Invocable<(A1, A2), InvocableResult: BooleanTestable>, A1, A2> BinaryPredicate<A1, A2>
    for F
{
}

pub trait PredicateUnsafe<A>: InvocableUnsafe<(A,), InvocableResult: BooleanTestableUnsafe> {}

impl<F: InvocableUnsafe<(A,), InvocableResult: BooleanTestableUnsafe>, A> PredicateUnsafe<A>
    for F
{
}

pub trait BinaryPredicateUnsafe<A1, A2>:
    InvocableUnsafe<(A1, A2), InvocableResult: BooleanTestableUnsafe>
{
}

impl<F: InvocableUnsafe<(A1, A2), InvocableResult: BooleanTestableUnsafe>, A1, A2>
    BinaryPredicateUnsafe<A1, A2> for F
{
}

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
