// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;
use std::io::{Seek, Write};

unsafe fn f1<T1: UnsafeCppRandomAccessIterator<T2>, T2: LessThanComparable>(a0: T1, a1: T1) {
    let __n = a1.iter_distance(&a0);
    let mut __order: Vec<isize> = (0..__n).collect();
    // TODO: C++ sort calls operator< once per comparison; this calls it twice.
    __order.sort_by(|&__x, &__y| {
        let __a = a0.iter_at(__x) as *const T2;
        let __b = a0.iter_at(__y) as *const T2;
        if <T2 as LessThanComparable>::is_less(__a.bind(), __b.bind()) {
            std::cmp::Ordering::Less
        } else if <T2 as LessThanComparable>::is_less(__b.bind(), __a.bind()) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    let __values: Vec<_> = __order
        .iter()
        .map(|&__i| std::ptr::read(a0.iter_at(__i)))
        .collect();
    for (__i, __v) in (0..__n).zip(__values) {
        std::ptr::write(a0.iter_at(__i), __v);
    }
}

unsafe fn f2<
    T1: UnsafeCppInputIterator<T3>,
    T2: UnsafeCppIterator<T4>,
    T3,
    T4: ZeroInitialization + MoveAssignable,
>(
    a0: T1,
    a1: T1,
    a2: T2,
) -> T2
where
    LvalueRef<T3>: ConvertibleTo<T4>,
{
    let mut __first = a0;
    let mut __out = a2;
    while <T1 as NotEqualComparable>::is_not_equal((&__first).bind(), (&a1).bind()) {
        object!(__value, T4, |__this| ConvertibleTo::convert(
            LvalueRef::<T3>::bind(__first.iter_deref()),
            __this
        ));
        MoveAssignable::move_assign(__out.iter_deref(), (&raw mut __value).bind());
        __first.iter_inc();
        __out.iter_inc();
    }
    __out
}

unsafe fn f3<T1: UnsafeCppInputIterator<T3>, T2, T3: Cpp17EqualityComparable<T2>>(
    a0: T1,
    a1: T1,
    a2: T2,
) -> T1 {
    let mut __it = a0;
    while <T1 as NotEqualComparable>::is_not_equal((&__it).bind(), (&a1).bind())
        && !<T3 as Cpp17EqualityComparable<T2>>::is_equal(__it.iter_deref().bind(), (&a2).bind())
    {
        __it.iter_inc();
    }
    __it
}

unsafe fn f6<T1: UnsafeCppRandomAccessIterator<T3>, T2, T3>(a0: T1, a1: T1, a2: T2)
where
    T2: Callable2<*const T3, *const T3, bool>,
{
    let __n = a1.iter_distance(&a0);
    let mut __order: Vec<isize> = (0..__n).collect();
    __order.sort_by(|&__x, &__y| {
        let __a = a0.iter_at(__x) as *const _;
        let __b = a0.iter_at(__y) as *const _;
        if a2.call(__a, __b) {
            std::cmp::Ordering::Less
        } else if a2.call(__b, __a) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    let __values: Vec<_> = __order
        .iter()
        .map(|&__i| std::ptr::read(a0.iter_at(__i)))
        .collect();
    for (__i, __v) in (0..__n).zip(__values) {
        std::ptr::write(a0.iter_at(__i), __v);
    }
}

unsafe fn f8<T1: UnsafeCppInputIterator<T2>, T2: LessThanComparable>(a0: T1, a1: T1) -> T1 {
    let mut __best = a0.clone();
    if <T1 as NotEqualComparable>::is_not_equal((&a0).bind(), (&a1).bind()) {
        let mut __it = a0;
        __it.iter_inc();
        while <T1 as NotEqualComparable>::is_not_equal((&__it).bind(), (&a1).bind()) {
            if <T2 as LessThanComparable>::is_less(
                __best.iter_deref().bind(),
                __it.iter_deref().bind(),
            ) {
                __best = __it.clone();
            }
            __it.iter_inc();
        }
    }
    __best
}

unsafe fn f9<T1: Swappable>(a0: LvalueRef<T1>, a1: LvalueRef<T1>) {
    <T1 as Swappable>::swap(a0, a1)
}

unsafe fn f10<T1: UnsafeCppInputIterator<T2>, T2: Cpp17EqualityComparable<T2> + Clone>(
    a0: T1,
    a1: T1,
) -> T1 {
    if <T1 as Cpp17EqualityComparable>::is_equal((&a0).bind(), (&a1).bind()) {
        a1
    } else {
        let mut __write = a0.clone();
        let mut __it = a0;
        __it.iter_inc();
        while <T1 as NotEqualComparable>::is_not_equal((&__it).bind(), (&a1).bind()) {
            if !<T2 as Cpp17EqualityComparable>::is_equal(
                __write.iter_deref().bind(),
                __it.iter_deref().bind(),
            ) {
                __write.iter_inc();
                *__write.iter_deref() = (*__it.iter_deref()).clone();
            }
            __it.iter_inc();
        }
        __write.iter_inc();
        __write
    }
}

unsafe fn f12<T1: UnsafeCppInputIterator<T2>, T2: Clone>(a0: T1, a1: T1, a2: T2) {
    let mut __it = a0;
    while <T1 as NotEqualComparable>::is_not_equal((&__it).bind(), (&a1).bind()) {
        *__it.iter_deref() = Clone::clone(&a2);
        __it.iter_inc();
    }
}

unsafe fn f13<T1: UnsafeCppInputIterator<libc::c_char>>(
    a0: T1,
    a1: T1,
    a2: &mut ::std::fs::File,
) -> ::std::fs::File {
    let mut __it = a0;
    let __out = &mut *a2;
    let mut __bytes: Vec<u8> = Vec::new();
    while <T1 as NotEqualComparable>::is_not_equal((&__it).bind(), (&a1).bind()) {
        __bytes.push(*__it.iter_deref() as u8);
        __it.iter_inc();
    }
    __out.write_all(&__bytes);
    __out.try_clone().unwrap()
}

unsafe fn f14<T1: Copy, T2>(a0: *mut T1, a1: *mut T1, a2: T2)
where
    T2: Callable2<T1, T1, bool>,
{
    let len = a1.offset_from(a0) as usize;
    ::std::slice::from_raw_parts_mut(a0, len).sort_by(|x, y| {
        if a2.call(*x, *y) {
            std::cmp::Ordering::Less
        } else if a2.call(*y, *x) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    })
}

unsafe fn f16<T1: LessThanComparable>(a0: *const T1, a1: *const T1) -> *const T1 {
    let __a: *const _ = a0;
    let __b: *const _ = a1;
    if <T1 as LessThanComparable>::is_less(__b.bind(), __a.bind()) {
        __b
    } else {
        __a
    }
}

unsafe fn f17<T1: LessThanComparable>(a0: *const T1, a1: *const T1) -> *const T1 {
    let __a: *const _ = a0;
    let __b: *const _ = a1;
    if <T1 as LessThanComparable>::is_less(__a.bind(), __b.bind()) {
        __b
    } else {
        __a
    }
}

unsafe fn f18<T1: UnsafeCppRandomAccessIterator<T2>, T2: Swappable>(a0: T1, a1: T1) {
    let __n = a1.iter_distance(&a0);
    for __i in (1..__n).rev() {
        let __j = libc::rand() as isize % (__i + 1);
        <T2 as Swappable>::swap(
            LvalueRef::bind(a0.iter_at(__i)),
            LvalueRef::bind(a0.iter_at(__j)),
        );
    }
}
