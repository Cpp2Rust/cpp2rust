// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;
use std::io::{Seek, Write};

unsafe fn f1<T1: UnsafeCppRandomAccessIterator<T2>, T2: LessThanComparableUnsafe>(a0: T1, a1: T1) {
    let __n = a1.iter_distance(&a0);
    let mut __order: Vec<isize> = (0..__n).collect();
    // TODO: C++ sort calls operator< once per comparison; this calls it twice.
    __order.sort_by(|&__x, &__y| {
        let __a = a0.iter_at(__x) as *const T2;
        let __b = a0.iter_at(__y) as *const T2;
        if ConvertibleToUnsafe::<bool>::convert_value(<T2 as LessThanComparableUnsafe>::less(
            LvalueRefUnsafe::<Const<T2>>::bind(__a),
            LvalueRefUnsafe::<Const<T2>>::bind(__b),
        )) {
            std::cmp::Ordering::Less
        } else if ConvertibleToUnsafe::<bool>::convert_value(<T2 as LessThanComparableUnsafe>::less(
            LvalueRefUnsafe::<Const<T2>>::bind(__b),
            LvalueRefUnsafe::<Const<T2>>::bind(__a),
        )) {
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
    T4: ZeroInitializationUnsafe + MoveAssignableUnsafe,
>(
    a0: T1,
    a1: T1,
    a2: T2,
) -> T2
where
    LvalueRefUnsafe<T3>: ConvertibleToUnsafe<T4>,
{
    let mut __first = a0;
    let mut __out = a2;
    while ConvertibleToUnsafe::<bool>::convert_value(
        <T1 as WeaklyEqualityComparableWithUnsafe>::not_equal(
            LvalueRefUnsafe::<Const<T1>>::bind(&raw const __first),
            LvalueRefUnsafe::<Const<T1>>::bind(&raw const a1),
        ),
    ) {
        object_unsafe!(__value, T4, |__this| ConvertibleToUnsafe::convert(
            LvalueRefUnsafe::<T3>::bind(__first.iter_deref()),
            __this
        ));
        MoveAssignableUnsafe::move_assign(
            __out.iter_deref(),
            RvalueRefUnsafe::<T4>::bind(&raw mut __value),
        );
        __first.iter_inc();
        __out.iter_inc();
    }
    __out
}

unsafe fn f3<
    T1: UnsafeCppInputIterator<T3>,
    T2: WeaklyEqualityComparableWithUnsafe<T3>,
    T3: WeaklyEqualityComparableWithUnsafe<T2>,
>(
    a0: T1,
    a1: T1,
    a2: T2,
) -> T1 {
    let mut __it = a0;
    while ConvertibleToUnsafe::<bool>::convert_value(
        <T1 as WeaklyEqualityComparableWithUnsafe>::not_equal(
            LvalueRefUnsafe::<Const<T1>>::bind(&raw const __it),
            LvalueRefUnsafe::<Const<T1>>::bind(&raw const a1),
        ),
    ) && !ConvertibleToUnsafe::<bool>::convert_value(
        <T3 as WeaklyEqualityComparableWithUnsafe<T2>>::equal(
            LvalueRefUnsafe::<Const<T3>>::bind(__it.iter_deref()),
            LvalueRefUnsafe::<Const<T2>>::bind(&raw const a2),
        ),
    ) {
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

unsafe fn f8<T1: UnsafeCppInputIterator<T2>, T2: LessThanComparableUnsafe>(a0: T1, a1: T1) -> T1 {
    let mut __best = a0.clone();
    if ConvertibleToUnsafe::<bool>::convert_value(
        <T1 as WeaklyEqualityComparableWithUnsafe>::not_equal(
            LvalueRefUnsafe::<Const<T1>>::bind(&raw const a0),
            LvalueRefUnsafe::<Const<T1>>::bind(&raw const a1),
        ),
    ) {
        let mut __it = a0;
        __it.iter_inc();
        while ConvertibleToUnsafe::<bool>::convert_value(
            <T1 as WeaklyEqualityComparableWithUnsafe>::not_equal(
                LvalueRefUnsafe::<Const<T1>>::bind(&raw const __it),
                LvalueRefUnsafe::<Const<T1>>::bind(&raw const a1),
            ),
        ) {
            if ConvertibleToUnsafe::<bool>::convert_value(<T2 as LessThanComparableUnsafe>::less(
                LvalueRefUnsafe::<Const<T2>>::bind(__best.iter_deref()),
                LvalueRefUnsafe::<Const<T2>>::bind(__it.iter_deref()),
            )) {
                __best = __it.clone();
            }
            __it.iter_inc();
        }
    }
    __best
}

unsafe fn f9<T1: SwappableUnsafe>(a0: *mut T1, a1: *mut T1) {
    let __a: *mut _ = a0;
    let __b: *mut _ = a1;
    SwappableUnsafe::swap(&mut *__a, __b)
}

unsafe fn f10<
    T1: UnsafeCppInputIterator<T2>,
    T2: WeaklyEqualityComparableWithUnsafe<T2> + Clone,
>(
    a0: T1,
    a1: T1,
) -> T1 {
    if ConvertibleToUnsafe::<bool>::convert_value(<T1 as WeaklyEqualityComparableWithUnsafe>::equal(
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a0),
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a1),
    )) {
        a1
    } else {
        let mut __write = a0.clone();
        let mut __it = a0;
        __it.iter_inc();
        while ConvertibleToUnsafe::<bool>::convert_value(
            <T1 as WeaklyEqualityComparableWithUnsafe>::not_equal(
                LvalueRefUnsafe::<Const<T1>>::bind(&raw const __it),
                LvalueRefUnsafe::<Const<T1>>::bind(&raw const a1),
            ),
        ) {
            if !ConvertibleToUnsafe::<bool>::convert_value(
                <T2 as WeaklyEqualityComparableWithUnsafe>::equal(
                    LvalueRefUnsafe::<Const<T2>>::bind(__write.iter_deref()),
                    LvalueRefUnsafe::<Const<T2>>::bind(__it.iter_deref()),
                ),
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
    while ConvertibleToUnsafe::<bool>::convert_value(
        <T1 as WeaklyEqualityComparableWithUnsafe>::not_equal(
            LvalueRefUnsafe::<Const<T1>>::bind(&raw const __it),
            LvalueRefUnsafe::<Const<T1>>::bind(&raw const a1),
        ),
    ) {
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
    while ConvertibleToUnsafe::<bool>::convert_value(
        <T1 as WeaklyEqualityComparableWithUnsafe>::not_equal(
            LvalueRefUnsafe::<Const<T1>>::bind(&raw const __it),
            LvalueRefUnsafe::<Const<T1>>::bind(&raw const a1),
        ),
    ) {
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

unsafe fn f16<T1: LessThanComparableUnsafe>(a0: *const T1, a1: *const T1) -> *const T1 {
    let __a: *const _ = a0;
    let __b: *const _ = a1;
    if ConvertibleToUnsafe::<bool>::convert_value(<T1 as LessThanComparableUnsafe>::less(
        LvalueRefUnsafe::<Const<T1>>::bind(__b),
        LvalueRefUnsafe::<Const<T1>>::bind(__a),
    )) {
        __b
    } else {
        __a
    }
}

unsafe fn f17<T1: LessThanComparableUnsafe>(a0: *const T1, a1: *const T1) -> *const T1 {
    let __a: *const _ = a0;
    let __b: *const _ = a1;
    if ConvertibleToUnsafe::<bool>::convert_value(<T1 as LessThanComparableUnsafe>::less(
        LvalueRefUnsafe::<Const<T1>>::bind(__a),
        LvalueRefUnsafe::<Const<T1>>::bind(__b),
    )) {
        __b
    } else {
        __a
    }
}

unsafe fn f18<T1: UnsafeCppRandomAccessIterator<T2>, T2: SwappableUnsafe>(a0: T1, a1: T1) {
    let __n = a1.iter_distance(&a0);
    for __i in (1..__n).rev() {
        let __j = libc::rand() as isize % (__i + 1);
        SwappableUnsafe::swap(&mut *a0.iter_at(__i), a0.iter_at(__j));
    }
}
