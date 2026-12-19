// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;
use std::io::{Seek, Write};

unsafe fn f1<T1: CppRandomAccessIterator<T2>, T2: LessThanComparable>(
    a0: ParameterObject<T1>,
    a1: ParameterObject<T1>,
) {
    let __first = a0.as_ptr();
    let __last = a1.as_ptr();
    let mut __n: isize = 0;
    Subtraction::subtraction(
        &raw mut __n,
        __last.bind_lvalue_const(),
        __first.bind_lvalue_const(),
    );
    let __at = |__i: isize| -> *mut T2 {
        Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const()).as_ptr()
    };
    let mut __order: Vec<isize> = (0..__n).collect();
    // TODO: C++ sort calls operator< once per comparison; this calls it twice.
    __order.sort_by(|&__x, &__y| {
        let __a = __at(__x) as *const T2;
        let __b = __at(__y) as *const T2;
        if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
            std::cmp::Ordering::Less
        } else if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    let __values: Vec<_> = __order
        .iter()
        .map(|&__i| std::ptr::read(__at(__i)))
        .collect();
    for (__i, __v) in (0..__n).zip(__values) {
        std::ptr::write(__at(__i), __v);
    }
}

unsafe fn f2<
    T1: CppInputIterator<T3>,
    T2: CppIterator<T4> + Indirection<IndirectionResult = LvalueRef<T4>>,
    T3: ZeroInitialization,
    T4: AssignableFrom<<T1 as Indirection>::IndirectionResult>,
>(
    ret: *mut T2,
    a0: ParameterObject<T1>,
    a1: ParameterObject<T1>,
    a2: ParameterObject<T2>,
) {
    let __first = a0.as_ptr();
    let __last = a1.as_ptr();
    let __out = a2.as_ptr();
    while NotEqualComparable::is_not_equal(__first.bind_lvalue_const(), __last.bind_lvalue_const())
    {
        T4::assign_from(
            Indirection::indirection(__out.bind_lvalue_const()),
            Indirection::indirection(__first.bind_lvalue_const()),
        );
        PrefixIncrement::prefix_increment(__first.bind_lvalue());
        PrefixIncrement::prefix_increment(__out.bind_lvalue());
    }
    Constructor::construct(ret, (__out.bind_rvalue(),));
}

unsafe fn f3<
    T1: CppInputIterator<T3>,
    T2: ByteRepr,
    T3: Cpp17EqualityComparable<T2, <T1 as Indirection>::IndirectionResult>,
>(
    ret: *mut T1,
    a0: ParameterObject<T1>,
    a1: ParameterObject<T1>,
    a2: T2,
) {
    let __it = a0.as_ptr();
    let __last = a1.as_ptr();
    while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const())
        && !Cpp17EqualityComparable::is_equal(
            Indirection::indirection(__it.bind_lvalue_const()),
            (&a2).bind_lvalue_const(),
        )
    {
        PrefixIncrement::prefix_increment(__it.bind_lvalue());
    }
    Constructor::construct(ret, (__it.bind_rvalue(),));
}

unsafe fn f6<T1: CppRandomAccessIterator<T3>, T2, T3>(
    a0: ParameterObject<T1>,
    a1: ParameterObject<T1>,
    a2: T2,
) where
    T2: Callable2<LvalueRef<Const<T3>>, LvalueRef<Const<T3>>, bool>,
{
    let __first = a0.as_ptr();
    let __last = a1.as_ptr();
    let mut __n: isize = 0;
    Subtraction::subtraction(
        &raw mut __n,
        __last.bind_lvalue_const(),
        __first.bind_lvalue_const(),
    );
    let __at = |__i: isize| -> *mut T3 {
        Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const()).as_ptr()
    };
    let mut __order: Vec<isize> = (0..__n).collect();
    __order.sort_by(|&__x, &__y| {
        let __a = __at(__x) as *const T3;
        let __b = __at(__y) as *const T3;
        if a2.call(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
            std::cmp::Ordering::Less
        } else if a2.call(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    let __values: Vec<_> = __order
        .iter()
        .map(|&__i| std::ptr::read(__at(__i)))
        .collect();
    for (__i, __v) in (0..__n).zip(__values) {
        std::ptr::write(__at(__i), __v);
    }
}

unsafe fn f8<
    T1: CppInputIterator<T2>,
    T2: LessThanComparable<
            T2,
            <T1 as Indirection>::IndirectionResult,
            <T1 as Indirection>::IndirectionResult,
        >,
>(
    ret: *mut T1,
    a0: ParameterObject<T1>,
    a1: ParameterObject<T1>,
) {
    let __it = a0.as_ptr();
    let __last = a1.as_ptr();
    Constructor::construct(ret, (__it.bind_lvalue_const(),));
    if NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) {
        PrefixIncrement::prefix_increment(__it.bind_lvalue());
        while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const())
        {
            if LessThanComparable::is_less(
                Indirection::indirection(ret.bind_lvalue_const()),
                Indirection::indirection(__it.bind_lvalue_const()),
            ) {
                CopyAssignable::copy_assign(ret.bind_lvalue(), __it.bind_lvalue_const());
            }
            PrefixIncrement::prefix_increment(__it.bind_lvalue());
        }
    }
}

unsafe fn f9<T1: MoveConstructible + MoveAssignable + Destructible>(
    a0: LvalueRef<T1>,
    a1: LvalueRef<T1>,
) {
    let mut __tmp = std::mem::MaybeUninit::<T1>::uninit();
    let __tmp = __tmp.as_mut_ptr();
    Constructor::construct(__tmp, (a0.as_ptr().bind_rvalue(),));
    MoveAssignable::move_assign(a0, a1.as_ptr().bind_rvalue());
    MoveAssignable::move_assign(a1, __tmp.bind_rvalue());
    Destructible::destroy(__tmp.bind_lvalue());
}

unsafe fn f10<
    T1: CppInputIterator<T2> + Indirection<IndirectionResult = LvalueRef<T2>>,
    T2: Cpp17EqualityComparable<T2, LvalueRef<T2>, LvalueRef<T2>> + AssignableFrom<LvalueRef<T2>>,
>(
    ret: *mut T1,
    a0: ParameterObject<T1>,
    a1: ParameterObject<T1>,
) {
    let __it = a0.as_ptr();
    let __last = a1.as_ptr();
    if Cpp17EqualityComparable::is_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) {
        Constructor::construct(ret, (__last.bind_rvalue(),));
    } else {
        Constructor::construct(ret, (__it.bind_lvalue_const(),));
        PrefixIncrement::prefix_increment(__it.bind_lvalue());
        while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const())
        {
            if !Cpp17EqualityComparable::is_equal(
                Indirection::indirection(ret.bind_lvalue_const()),
                Indirection::indirection(__it.bind_lvalue_const()),
            ) {
                PrefixIncrement::prefix_increment(ret.bind_lvalue());
                T2::assign_from(
                    Indirection::indirection(ret.bind_lvalue_const()),
                    Indirection::indirection(__it.bind_lvalue_const()),
                );
            }
            PrefixIncrement::prefix_increment(__it.bind_lvalue());
        }
        PrefixIncrement::prefix_increment(ret.bind_lvalue());
    }
}

unsafe fn f12<
    T1: CppInputIterator<T3> + Indirection<IndirectionResult = LvalueRef<T3>>,
    T2: ZeroInitialization,
    T3: AssignableFrom<LvalueRef<Const<T2>>>,
>(
    a0: ParameterObject<T1>,
    a1: ParameterObject<T1>,
    a2: T2,
) {
    let __it = a0.as_ptr();
    let __last = a1.as_ptr();
    while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) {
        T3::assign_from(
            Indirection::indirection(__it.bind_lvalue_const()),
            (&a2).bind_lvalue_const(),
        );
        PrefixIncrement::prefix_increment(__it.bind_lvalue());
    }
}

unsafe fn f13<T1: CppInputIterator<T2>, T2>(
    a0: ParameterObject<T1>,
    a1: ParameterObject<T1>,
    a2: *mut ::std::fs::File,
) -> *mut ::std::fs::File
where
    <T1 as Indirection>::IndirectionResult: ConvertibleTo<libc::c_char>,
{
    let __it = a0.as_ptr();
    let __last = a1.as_ptr();
    let __out = &mut *a2;
    let mut __bytes: Vec<u8> = Vec::new();
    while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) {
        let mut __c: libc::c_char = 0;
        let mut __r = Indirection::indirection(__it.bind_lvalue_const());
        ConvertibleTo::convert(&raw mut __c, (&raw mut __r).bind_rvalue());
        __bytes.push(__c as u8);
        PrefixIncrement::prefix_increment(__it.bind_lvalue());
    }
    __out.write_all(&__bytes);
    a2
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
    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
        __b
    } else {
        __a
    }
}

unsafe fn f17<T1: LessThanComparable>(a0: *const T1, a1: *const T1) -> *const T1 {
    let __a: *const _ = a0;
    let __b: *const _ = a1;
    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
        __b
    } else {
        __a
    }
}

unsafe fn f18<T1: CppRandomAccessIterator<T2>, T2: Swappable>(
    a0: ParameterObject<T1>,
    a1: ParameterObject<T1>,
) {
    let __first = a0.as_ptr();
    let __last = a1.as_ptr();
    let mut __n: isize = 0;
    Subtraction::subtraction(
        &raw mut __n,
        __last.bind_lvalue_const(),
        __first.bind_lvalue_const(),
    );
    let __at = |__i: isize| -> LvalueRef<T2> {
        Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
    };
    for __i in (1..__n).rev() {
        let __j = libc::rand() as isize % (__i + 1);
        Swappable::swap(__at(__i), __at(__j));
    }
}
