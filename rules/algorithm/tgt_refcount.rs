// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;
use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;

fn f1<T1: CppRandomAccessIterator<T2>, T2: LessThanComparable + Clone + ByteRepr>(a0: T1, a1: T1) {
    let __first: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    let __distance: Value<isize> = Rc::new(RefCell::new(0));
    Subtraction::subtraction(
        __distance.as_pointer(),
        __last.as_pointer().bind_lvalue_const(),
        __first.as_pointer().bind_lvalue_const(),
    );
    let __n: isize = __distance.as_pointer().read();
    let __at = |__i: isize| -> Ptr<T2> {
        let __index: Value<isize> = Rc::new(RefCell::new(__i));
        Subscripting::subscripting(
            __first.as_pointer().bind_lvalue_const(),
            __index.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
    let mut __order: Vec<isize> = (0..__n).collect();
    // TODO: C++ sort calls operator< once per comparison; this calls it twice.
    __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
    reorder(__order, __at);
}

fn f2<
    T1: CppInputIterator<T3>,
    T2: CppIterator<T4>,
    T3: ByteRepr,
    T4: MoveAssignable + Destructible + ZeroInitialization + ByteRepr,
>(
    ret: Ptr<T2>,
    a0: T1,
    a1: T1,
    a2: T2,
) where
    LvalueRef<T3>: ConvertibleTo<T4>,
{
    let __first: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    let __out: Value<T2> = Rc::new(RefCell::new(a2));
    while NotEqualComparable::is_not_equal(
        __first.as_pointer().bind_lvalue_const(),
        __last.as_pointer().bind_lvalue_const(),
    ) {
        object!(__value, T4, |__this| ConvertibleTo::convert(
            LvalueRef::<T3>::bind(
                Indirection::indirection(__first.as_pointer().bind_lvalue_const()).as_pointer()
            ),
            __this
        ));
        MoveAssignable::move_assign(
            Indirection::indirection(__out.as_pointer().bind_lvalue_const()).as_pointer(),
            __value.as_pointer().bind_rvalue(),
        );
        PrefixIncrement::prefix_increment(__first.as_pointer().bind_lvalue());
        PrefixIncrement::prefix_increment(__out.as_pointer().bind_lvalue());
    }
    MoveConstructible::move_constructor(ret, __out.as_pointer().bind_rvalue());
}

fn f3<T1: CppInputIterator<T3>, T2: ByteRepr, T3: Cpp17EqualityComparable<T2> + ByteRepr>(
    ret: Ptr<T1>,
    a0: T1,
    a1: T1,
    a2: Ptr<T2>,
) {
    let __it: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    while NotEqualComparable::is_not_equal(
        __it.as_pointer().bind_lvalue_const(),
        __last.as_pointer().bind_lvalue_const(),
    ) && !Cpp17EqualityComparable::is_equal(
        Indirection::indirection(__it.as_pointer().bind_lvalue_const())
            .as_pointer()
            .bind_lvalue_const(),
        a2.clone().bind_lvalue_const(),
    ) {
        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
    }
    MoveConstructible::move_constructor(ret, __it.as_pointer().bind_rvalue());
}

fn f6<T1: CppRandomAccessIterator<T3>, T2, T3: Clone + ByteRepr>(a0: T1, a1: T1, a2: T2)
where
    T2: Callable2<Ptr<T3>, Ptr<T3>, bool>,
{
    let __first: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    let __distance: Value<isize> = Rc::new(RefCell::new(0));
    Subtraction::subtraction(
        __distance.as_pointer(),
        __last.as_pointer().bind_lvalue_const(),
        __first.as_pointer().bind_lvalue_const(),
    );
    let __n: isize = __distance.as_pointer().read();
    let __at = |__i: isize| -> Ptr<T3> {
        let __index: Value<isize> = Rc::new(RefCell::new(__i));
        Subscripting::subscripting(
            __first.as_pointer().bind_lvalue_const(),
            __index.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
    let mut __order: Vec<isize> = (0..__n).collect();
    __order.sort_by(|&__x, &__y| {
        let __a = __at(__x);
        let __b = __at(__y);
        if a2.call(__a.clone(), __b.clone()) {
            std::cmp::Ordering::Less
        } else if a2.call(__b, __a) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    reorder(__order, __at);
}

fn f8<T1: CppInputIterator<T2> + ZeroInitialization, T2: LessThanComparable>(
    ret: Ptr<T1>,
    a0: T1,
    a1: T1,
) {
    let __it: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    object!(__best, T1, |__this| CopyConstructible::copy_constructor(
        __this,
        __it.as_pointer().bind_lvalue_const()
    ));
    if NotEqualComparable::is_not_equal(
        __it.as_pointer().bind_lvalue_const(),
        __last.as_pointer().bind_lvalue_const(),
    ) {
        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
        while NotEqualComparable::is_not_equal(
            __it.as_pointer().bind_lvalue_const(),
            __last.as_pointer().bind_lvalue_const(),
        ) {
            if LessThanComparable::is_less(
                Indirection::indirection(__best.as_pointer().bind_lvalue_const())
                    .as_pointer()
                    .bind_lvalue_const(),
                Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                    .as_pointer()
                    .bind_lvalue_const(),
            ) {
                CopyAssignable::copy_assign(
                    __best.as_pointer(),
                    __it.as_pointer().bind_lvalue_const(),
                );
            }
            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
        }
    }
    MoveConstructible::move_constructor(ret, __best.as_pointer().bind_rvalue());
}

fn f9<T1: Swappable>(a0: LvalueRef<T1>, a1: LvalueRef<T1>) {
    Swappable::swap(a0, a1)
}

fn f10<
    T1: CppInputIterator<T2> + ZeroInitialization,
    T2: Cpp17EqualityComparable<T2> + TriviallyCopyable + ByteRepr,
>(
    ret: Ptr<T1>,
    a0: T1,
    a1: T1,
) {
    let __it: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    if Cpp17EqualityComparable::is_equal(
        __it.as_pointer().bind_lvalue_const(),
        __last.as_pointer().bind_lvalue_const(),
    ) {
        MoveConstructible::move_constructor(ret, __last.as_pointer().bind_rvalue());
    } else {
        object!(__write, T1, |__this| CopyConstructible::copy_constructor(
            __this,
            __it.as_pointer().bind_lvalue_const()
        ));
        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
        while NotEqualComparable::is_not_equal(
            __it.as_pointer().bind_lvalue_const(),
            __last.as_pointer().bind_lvalue_const(),
        ) {
            if !Cpp17EqualityComparable::is_equal(
                Indirection::indirection(__write.as_pointer().bind_lvalue_const())
                    .as_pointer()
                    .bind_lvalue_const(),
                Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                    .as_pointer()
                    .bind_lvalue_const(),
            ) {
                PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                Indirection::indirection(__write.as_pointer().bind_lvalue_const())
                    .as_pointer()
                    .write(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                            .as_pointer()
                            .read(),
                    );
            }
            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
        }
        PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
        MoveConstructible::move_constructor(ret, __write.as_pointer().bind_rvalue());
    }
}

fn f12<
    T1: CppInputIterator<T3>,
    T2: ByteRepr,
    T3: MoveAssignable + Destructible + ZeroInitialization + ByteRepr,
>(
    a0: T1,
    a1: T1,
    a2: Ptr<T2>,
) where
    LvalueRef<Const<T2>>: ConvertibleTo<T3>,
{
    let __it: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    while NotEqualComparable::is_not_equal(
        __it.as_pointer().bind_lvalue_const(),
        __last.as_pointer().bind_lvalue_const(),
    ) {
        object!(__value, T3, |__this| ConvertibleTo::convert(
            LvalueRef::<Const<T2>>::bind(a2.clone()),
            __this
        ));
        MoveAssignable::move_assign(
            Indirection::indirection(__it.as_pointer().bind_lvalue_const()).as_pointer(),
            __value.as_pointer().bind_rvalue(),
        );
        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
    }
}

fn f13<T1: CppInputIterator<i8>>(a0: T1, a1: T1, a2: Ptr<::std::fs::File>) -> Ptr<::std::fs::File> {
    let __it: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    let mut __bytes: Vec<u8> = Vec::new();
    while NotEqualComparable::is_not_equal(
        __it.as_pointer().bind_lvalue_const(),
        __last.as_pointer().bind_lvalue_const(),
    ) {
        __bytes.push(
            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                .as_pointer()
                .read() as u8,
        );
        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
    }
    a2.with(|__out| {
        let mut __out: &::std::fs::File = __out;
        __out.write_all(&__bytes)
    });
    a2
}

fn f14<T1: TriviallyCopyable + ByteRepr, T2>(a0: Ptr<T1>, a1: Ptr<T1>, a2: T2)
where
    T2: Callable2<T1, T1, bool>,
{
    let __first: Value<Ptr<T1>> = Rc::new(RefCell::new(a0));
    let __last: Value<Ptr<T1>> = Rc::new(RefCell::new(a1));
    let __distance: Value<isize> = Rc::new(RefCell::new(0));
    Subtraction::subtraction(
        __distance.as_pointer(),
        __last.as_pointer().bind_lvalue_const(),
        __first.as_pointer().bind_lvalue_const(),
    );
    let __n: isize = __distance.as_pointer().read();
    let __at = |__i: isize| -> Ptr<T1> {
        let __index: Value<isize> = Rc::new(RefCell::new(__i));
        Subscripting::subscripting(
            __first.as_pointer().bind_lvalue_const(),
            __index.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
    let mut __order: Vec<isize> = (0..__n).collect();
    __order.sort_by(|&__x, &__y| {
        let __a = __at(__x);
        let __b = __at(__y);
        if a2.call(__a.read(), __b.read()) {
            std::cmp::Ordering::Less
        } else if a2.call(__b.read(), __a.read()) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    reorder(__order, __at);
}

fn f16<T1: LessThanComparable>(a0: Ptr<T1>, a1: Ptr<T1>) -> Ptr<T1> {
    if LessThanComparable::is_less(
        a1.clone().bind_lvalue_const(),
        a0.clone().bind_lvalue_const(),
    ) {
        a1
    } else {
        a0
    }
}

fn f17<T1: LessThanComparable>(a0: Ptr<T1>, a1: Ptr<T1>) -> Ptr<T1> {
    if LessThanComparable::is_less(
        a0.clone().bind_lvalue_const(),
        a1.clone().bind_lvalue_const(),
    ) {
        a1
    } else {
        a0
    }
}

fn f18<T1: CppRandomAccessIterator<T2>, T2: Swappable>(a0: T1, a1: T1) {
    let __first: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    let __distance: Value<isize> = Rc::new(RefCell::new(0));
    Subtraction::subtraction(
        __distance.as_pointer(),
        __last.as_pointer().bind_lvalue_const(),
        __first.as_pointer().bind_lvalue_const(),
    );
    let __n: isize = __distance.as_pointer().read();
    let __at = |__i: isize| -> LvalueRef<T2> {
        let __index: Value<isize> = Rc::new(RefCell::new(__i));
        Subscripting::subscripting(
            __first.as_pointer().bind_lvalue_const(),
            __index.as_pointer().bind_lvalue_const(),
        )
    };
    let __random = std::hash::RandomState::new();
    for __i in (1..__n).rev() {
        let __j = (std::hash::BuildHasher::hash_one(&__random, __i) % (__i + 1) as u64) as isize;
        Swappable::swap(__at(__i), __at(__j));
    }
}
