// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::rc::Rc;

use crate::{
    AsPointer, BinaryPredicate, BinaryPredicateUnsafe, ByteRepr, Const, ConstReferenceBinding,
    ConvertibleTo, ConvertibleToUnsafe, CppRandomAccessIterator, CppRandomAccessIteratorUnsafe,
    LessThanComparable, LvalueRef, LvalueRefUnsafe, ParameterObject, ParameterObjectUnsafe, Ptr,
    ReferenceBinding, RvalueRef, RvalueRefUnsafe, Subscripting, SubscriptingUnsafe, Subtraction,
    SubtractionUnsafe, Value, reorder,
};

// What std::min and std::max compare: const references, or values of primitive
// types, which no user code compares.
pub trait LessThanOperand {
    fn is_less_than(&self, other: &Self) -> bool;
}

impl<T: PartialOrd> LessThanOperand for T {
    fn is_less_than(&self, other: &Self) -> bool {
        self < other
    }
}

impl<T: LessThanComparable> LessThanOperand for LvalueRef<Const<T>> {
    fn is_less_than(&self, other: &Self) -> bool {
        T::is_less(self.clone(), other.clone())
    }
}

// [alg.min.max]/4
pub fn min<S: LessThanOperand>(a: S, b: S) -> S {
    if b.is_less_than(&a) { b } else { a }
}

// [alg.min.max]/12
pub fn max<S: LessThanOperand>(a: S, b: S) -> S {
    if a.is_less_than(&b) { b } else { a }
}

// [stable.sort]
pub fn stable_sort<I, T, C>(
    first: ParameterObject<I>,
    last: ParameterObject<I>,
    comp: ParameterObject<C>,
) where
    I: CppRandomAccessIterator<T>,
    T: ByteRepr,
    C: BinaryPredicate<LvalueRef<T>, LvalueRef<T>>,
{
    let distance: Value<isize> = Rc::new(RefCell::new(0));
    Subtraction::subtraction(
        distance.as_pointer(),
        last.as_pointer().bind_lvalue_const(),
        first.as_pointer().bind_lvalue_const(),
    );
    let n: isize = distance.as_pointer().read();
    let at = |i: isize| -> Ptr<T> {
        let index: Value<isize> = Rc::new(RefCell::new(i));
        Subscripting::subscripting(
            first.as_pointer().bind_lvalue_const(),
            index.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
    let less = |a: Ptr<T>, b: Ptr<T>| -> bool {
        let result: Value<C::InvocableResult> = Rc::new(RefCell::new(C::invoke(
            comp.as_pointer().bind_lvalue(),
            (a.bind_lvalue(), b.bind_lvalue()),
        )));
        let value: Value<bool> = Rc::new(RefCell::new(false));
        <C::InvocableResult as ConvertibleTo<bool>>::convert(
            value.as_pointer(),
            RvalueRef::bind(result.as_pointer()),
        );
        *value.borrow()
    };
    let mut order: Vec<isize> = (0..n).collect();
    order.sort_by(|&x, &y| {
        if less(at(x), at(y)) {
            std::cmp::Ordering::Less
        } else if less(at(y), at(x)) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    reorder(order, at);
}

// [stable.sort]
/// # Safety
/// `first` and `last` point to iterators to a range of live elements, and
/// `comp` to a live object.
pub unsafe fn stable_sort_unsafe<I, T, C>(
    first: ParameterObjectUnsafe<I>,
    last: ParameterObjectUnsafe<I>,
    comp: ParameterObjectUnsafe<C>,
) where
    I: CppRandomAccessIteratorUnsafe<T>,
    C: BinaryPredicateUnsafe<LvalueRefUnsafe<T>, LvalueRefUnsafe<T>>,
{
    let first = first.as_ptr();
    let last = last.as_ptr();
    let comp = comp.as_ptr();
    unsafe {
        let mut n: isize = 0;
        SubtractionUnsafe::subtraction(
            &raw mut n,
            last.bind_lvalue_const(),
            first.bind_lvalue_const(),
        );
        let at = |i: isize| -> *mut T {
            SubscriptingUnsafe::subscripting(first.bind_lvalue_const(), (&i).bind_lvalue_const())
                .as_ptr()
        };
        let less = |a: *mut T, b: *mut T| -> bool {
            let mut result = C::invoke(comp.bind_lvalue(), (a.bind_lvalue(), b.bind_lvalue()));
            let mut value = false;
            <C::InvocableResult as ConvertibleToUnsafe<bool>>::convert(
                &raw mut value,
                RvalueRefUnsafe::bind(&raw mut result),
            );
            value
        };
        let mut order: Vec<isize> = (0..n).collect();
        order.sort_by(|&x, &y| {
            if less(at(x), at(y)) {
                std::cmp::Ordering::Less
            } else if less(at(y), at(x)) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let values: Vec<T> = order.iter().map(|&i| std::ptr::read(at(i))).collect();
        for (i, v) in (0..n).zip(values) {
            std::ptr::write(at(i), v);
        }
    }
}
