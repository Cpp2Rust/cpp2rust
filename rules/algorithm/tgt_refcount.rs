// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;
use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;

fn f1<T1: CppRandomAccessIterator<T2>, T2: LessThanComparable + Clone + ByteRepr>(a0: T1, a1: T1) {
    let __n = a1.iter_distance(&a0);
    let mut __order: Vec<isize> = (0..__n).collect();
    // TODO: C++ sort calls operator< once per comparison; this calls it twice.
    __order.sort_by(|&__x, &__y| cpp_cmp(&a0.iter_at(__x), &a0.iter_at(__y)));
    reorder(__order, |__i| a0.iter_at(__i));
}

fn f2<
    T1: CppInputIterator<T3>,
    T2: CppIterator<T4>,
    T3: ByteRepr,
    T4: MoveAssignable + ZeroInitialization,
>(
    a0: T1,
    a1: T1,
    a2: T2,
) -> T2
where
    LvalueRef<T3>: ConvertibleTo<T4>,
{
    let __first: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    let mut __out = a2;
    while ConvertibleTo::<bool>::convert_value(<T1 as WeaklyEqualityComparableWith>::not_equal(
        LvalueRef::<Const<T1>>::bind(__first.as_pointer()),
        LvalueRef::<Const<T1>>::bind(__last.as_pointer()),
    )) {
        object!(__value, T4, |__this| ConvertibleTo::convert(
            LvalueRef::<T3>::bind(__first.borrow().iter_deref()),
            __this
        ));
        MoveAssignable::move_assign(
            __out.iter_deref(),
            RvalueRef::<T4>::bind(__value.as_pointer()),
        );
        __first.borrow_mut().iter_inc();
        __out.iter_inc();
    }
    __out
}

fn f3<
    T1: CppInputIterator<T3>,
    T2: WeaklyEqualityComparableWith<T3>,
    T3: WeaklyEqualityComparableWith<T2>,
>(
    a0: T1,
    a1: T1,
    a2: Ptr<T2>,
) -> T1 {
    let __it: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    while ConvertibleTo::<bool>::convert_value(<T1 as WeaklyEqualityComparableWith>::not_equal(
        LvalueRef::<Const<T1>>::bind(__it.as_pointer()),
        LvalueRef::<Const<T1>>::bind(__last.as_pointer()),
    )) && !ConvertibleTo::<bool>::convert_value(<T3 as WeaklyEqualityComparableWith<T2>>::equal(
        LvalueRef::<Const<T3>>::bind(__it.borrow().iter_deref()),
        LvalueRef::<Const<T2>>::bind(a2.clone()),
    )) {
        __it.borrow_mut().iter_inc();
    }
    __it.borrow().clone()
}

fn f6<T1: CppRandomAccessIterator<T3>, T2, T3: Clone + ByteRepr>(a0: T1, a1: T1, a2: T2)
where
    T2: Callable2<Ptr<T3>, Ptr<T3>, bool>,
{
    let __n = a1.iter_distance(&a0);
    let mut __order: Vec<isize> = (0..__n).collect();
    __order.sort_by(|&__x, &__y| {
        let __a = a0.iter_at(__x);
        let __b = a0.iter_at(__y);
        if a2.call(__a.clone(), __b.clone()) {
            std::cmp::Ordering::Less
        } else if a2.call(__b, __a) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    reorder(__order, |__i| a0.iter_at(__i));
}

fn f8<T1: CppInputIterator<T2>, T2: LessThanComparable>(a0: T1, a1: T1) -> T1 {
    let __it: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    let mut __best = __it.borrow().clone();
    if ConvertibleTo::<bool>::convert_value(<T1 as WeaklyEqualityComparableWith>::not_equal(
        LvalueRef::<Const<T1>>::bind(__it.as_pointer()),
        LvalueRef::<Const<T1>>::bind(__last.as_pointer()),
    )) {
        __it.borrow_mut().iter_inc();
        while ConvertibleTo::<bool>::convert_value(<T1 as WeaklyEqualityComparableWith>::not_equal(
            LvalueRef::<Const<T1>>::bind(__it.as_pointer()),
            LvalueRef::<Const<T1>>::bind(__last.as_pointer()),
        )) {
            if ConvertibleTo::<bool>::convert_value(<T2 as LessThanComparable>::less(
                LvalueRef::<Const<T2>>::bind(__best.iter_deref()),
                LvalueRef::<Const<T2>>::bind(__it.borrow().iter_deref()),
            )) {
                __best = __it.borrow().clone();
            }
            __it.borrow_mut().iter_inc();
        }
    }
    __best
}

fn f9<T1: Swappable>(a0: Ptr<T1>, a1: Ptr<T1>) {
    Swappable::swap(a0, a1)
}

fn f10<
    T1: CppInputIterator<T2>,
    T2: WeaklyEqualityComparableWith<T2> + TriviallyCopyable + ByteRepr,
>(
    a0: T1,
    a1: T1,
) -> T1 {
    let __it: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    if ConvertibleTo::<bool>::convert_value(<T1 as WeaklyEqualityComparableWith>::equal(
        LvalueRef::<Const<T1>>::bind(__it.as_pointer()),
        LvalueRef::<Const<T1>>::bind(__last.as_pointer()),
    )) {
        __last.borrow().clone()
    } else {
        let mut __write = __it.borrow().clone();
        __it.borrow_mut().iter_inc();
        while ConvertibleTo::<bool>::convert_value(<T1 as WeaklyEqualityComparableWith>::not_equal(
            LvalueRef::<Const<T1>>::bind(__it.as_pointer()),
            LvalueRef::<Const<T1>>::bind(__last.as_pointer()),
        )) {
            if !ConvertibleTo::<bool>::convert_value(<T2 as WeaklyEqualityComparableWith>::equal(
                LvalueRef::<Const<T2>>::bind(__write.iter_deref()),
                LvalueRef::<Const<T2>>::bind(__it.borrow().iter_deref()),
            )) {
                __write.iter_inc();
                __write
                    .iter_deref()
                    .write(__it.borrow().iter_deref().read());
            }
            __it.borrow_mut().iter_inc();
        }
        __write.iter_inc();
        __write
    }
}

fn f12<T1: CppInputIterator<T2>, T2: Clone + ByteRepr>(a0: T1, a1: T1, a2: T2) {
    let __it: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    while ConvertibleTo::<bool>::convert_value(<T1 as WeaklyEqualityComparableWith>::not_equal(
        LvalueRef::<Const<T1>>::bind(__it.as_pointer()),
        LvalueRef::<Const<T1>>::bind(__last.as_pointer()),
    )) {
        __it.borrow().iter_deref().write(Clone::clone(&a2));
        __it.borrow_mut().iter_inc();
    }
}

fn f13<T1: CppInputIterator<i8>>(a0: T1, a1: T1, a2: &mut ::std::fs::File) -> ::std::fs::File {
    let __it: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    let __out = &mut *a2;
    let mut __bytes: Vec<u8> = Vec::new();
    while ConvertibleTo::<bool>::convert_value(<T1 as WeaklyEqualityComparableWith>::not_equal(
        LvalueRef::<Const<T1>>::bind(__it.as_pointer()),
        LvalueRef::<Const<T1>>::bind(__last.as_pointer()),
    )) {
        __bytes.push(__it.borrow().iter_deref().read() as u8);
        __it.borrow_mut().iter_inc();
    }
    __out.write_all(&__bytes);
    __out.try_clone().unwrap()
}

fn f14<T1: TriviallyCopyable + ByteRepr, T2>(a0: Ptr<T1>, a1: Ptr<T1>, a2: T2)
where
    T2: Callable2<T1, T1, bool>,
{
    let __n = a1.iter_distance(&a0);
    let mut __order: Vec<isize> = (0..__n).collect();
    __order.sort_by(|&__x, &__y| {
        let __a = a0.iter_at(__x);
        let __b = a0.iter_at(__y);
        if a2.call(__a.read(), __b.read()) {
            std::cmp::Ordering::Less
        } else if a2.call(__b.read(), __a.read()) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    reorder(__order, |__i| a0.iter_at(__i));
}

fn f16<T1: LessThanComparable>(a0: Ptr<T1>, a1: Ptr<T1>) -> Ptr<T1> {
    if ConvertibleTo::<bool>::convert_value(<T1 as LessThanComparable>::less(
        LvalueRef::<Const<T1>>::bind(a1.clone()),
        LvalueRef::<Const<T1>>::bind(a0.clone()),
    )) {
        a1
    } else {
        a0
    }
}

fn f17<T1: LessThanComparable>(a0: Ptr<T1>, a1: Ptr<T1>) -> Ptr<T1> {
    if ConvertibleTo::<bool>::convert_value(<T1 as LessThanComparable>::less(
        LvalueRef::<Const<T1>>::bind(a0.clone()),
        LvalueRef::<Const<T1>>::bind(a1.clone()),
    )) {
        a1
    } else {
        a0
    }
}

fn f18<T1: CppRandomAccessIterator<T2>, T2: Swappable>(a0: T1, a1: T1) {
    let __n = a1.iter_distance(&a0);
    let __random = std::hash::RandomState::new();
    for __i in (1..__n).rev() {
        let __j = (std::hash::BuildHasher::hash_one(&__random, __i) % (__i + 1) as u64) as isize;
        Swappable::swap(a0.iter_at(__i), a0.iter_at(__j));
    }
}
