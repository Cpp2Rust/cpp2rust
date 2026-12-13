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
        ({
            let __r: Value<<T1 as Subscripting<isize>>::SubscriptingResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Subscripting::subscripting(
                __r.as_pointer(),
                __first.as_pointer().bind_lvalue_const(),
                __index.as_pointer().bind_lvalue_const(),
            );
            RefCell::replace(&__r, ZeroInitialization::zero_init())
        })
        .as_pointer()
    };
    let mut __order: Vec<isize> = (0..__n).collect();
    // TODO: C++ sort calls operator< once per comparison; this calls it twice.
    __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
    reorder(__order, __at);
}

fn f2<
    T1: CppInputIterator<T3>,
    T2: CppIterator<T4> + Indirection<IndirectionResult = LvalueRef<T4>>,
    T3: ByteRepr,
    T4: AssignableFrom<<T1 as Indirection>::IndirectionResult> + ByteRepr,
>(
    ret: Ptr<T2>,
    a0: T1,
    a1: T1,
    a2: T2,
) {
    let __first: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    let __out: Value<T2> = Rc::new(RefCell::new(a2));
    while NotEqualComparable::is_not_equal(
        __first.as_pointer().bind_lvalue_const(),
        __last.as_pointer().bind_lvalue_const(),
    ) {
        T4::assign_from(
            {
                let __r: Value<<T2 as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(__r.as_pointer(), __out.as_pointer().bind_lvalue_const());
                RefCell::replace(&__r, ZeroInitialization::zero_init())
            },
            {
                let __r: Value<<T1 as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(
                    __r.as_pointer(),
                    __first.as_pointer().bind_lvalue_const(),
                );
                RefCell::replace(&__r, ZeroInitialization::zero_init())
            },
        );
        let __r: Value<<T1 as PrefixIncrement>::PrefixIncrementResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PrefixIncrement::prefix_increment(__r.as_pointer(), __first.as_pointer().bind_lvalue());
        let __r: Value<<T2 as PrefixIncrement>::PrefixIncrementResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PrefixIncrement::prefix_increment(__r.as_pointer(), __out.as_pointer().bind_lvalue());
    }
    MoveConstructible::move_constructor(ret, __out.as_pointer().bind_rvalue());
}

fn f3<
    T1: CppInputIterator<T3>,
    T2: ByteRepr,
    T3: Cpp17EqualityComparable<T2, <T1 as Indirection>::IndirectionResult> + ByteRepr,
>(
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
    ) && !T3::is_equal(
        {
            let __r: Value<<T1 as Indirection>::IndirectionResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Indirection::indirection(__r.as_pointer(), __it.as_pointer().bind_lvalue_const());
            RefCell::replace(&__r, ZeroInitialization::zero_init())
        },
        a2.clone().bind_lvalue_const(),
    ) {
        let __r: Value<<T1 as PrefixIncrement>::PrefixIncrementResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue());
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
        ({
            let __r: Value<<T1 as Subscripting<isize>>::SubscriptingResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Subscripting::subscripting(
                __r.as_pointer(),
                __first.as_pointer().bind_lvalue_const(),
                __index.as_pointer().bind_lvalue_const(),
            );
            RefCell::replace(&__r, ZeroInitialization::zero_init())
        })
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

fn f8<
    T1: CppInputIterator<T2> + ZeroInitialization,
    T2: LessThanComparable<
            T2,
            <T1 as Indirection>::IndirectionResult,
            <T1 as Indirection>::IndirectionResult,
        >,
>(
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
        let __r: Value<<T1 as PrefixIncrement>::PrefixIncrementResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue());
        while NotEqualComparable::is_not_equal(
            __it.as_pointer().bind_lvalue_const(),
            __last.as_pointer().bind_lvalue_const(),
        ) {
            if T2::is_less(
                {
                    let __r: Value<<T1 as Indirection>::IndirectionResult> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Indirection::indirection(
                        __r.as_pointer(),
                        __best.as_pointer().bind_lvalue_const(),
                    );
                    RefCell::replace(&__r, ZeroInitialization::zero_init())
                },
                {
                    let __r: Value<<T1 as Indirection>::IndirectionResult> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Indirection::indirection(
                        __r.as_pointer(),
                        __it.as_pointer().bind_lvalue_const(),
                    );
                    RefCell::replace(&__r, ZeroInitialization::zero_init())
                },
            ) {
                CopyAssignable::copy_assign(
                    __best.as_pointer(),
                    __it.as_pointer().bind_lvalue_const(),
                );
            }
            let __r: Value<<T1 as PrefixIncrement>::PrefixIncrementResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue());
        }
    }
    MoveConstructible::move_constructor(ret, __best.as_pointer().bind_rvalue());
}

fn f9<T1: Swappable>(a0: LvalueRef<T1>, a1: LvalueRef<T1>) {
    Swappable::swap(a0, a1)
}

fn f10<
    T1: CppInputIterator<T2> + Indirection<IndirectionResult = LvalueRef<T2>> + ZeroInitialization,
    T2: Cpp17EqualityComparable<T2, LvalueRef<T2>, LvalueRef<T2>>
        + AssignableFrom<LvalueRef<T2>>
        + ByteRepr,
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
        let __r: Value<<T1 as PrefixIncrement>::PrefixIncrementResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue());
        while NotEqualComparable::is_not_equal(
            __it.as_pointer().bind_lvalue_const(),
            __last.as_pointer().bind_lvalue_const(),
        ) {
            if !T2::is_equal(
                {
                    let __r: Value<<T1 as Indirection>::IndirectionResult> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Indirection::indirection(
                        __r.as_pointer(),
                        __write.as_pointer().bind_lvalue_const(),
                    );
                    RefCell::replace(&__r, ZeroInitialization::zero_init())
                },
                {
                    let __r: Value<<T1 as Indirection>::IndirectionResult> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Indirection::indirection(
                        __r.as_pointer(),
                        __it.as_pointer().bind_lvalue_const(),
                    );
                    RefCell::replace(&__r, ZeroInitialization::zero_init())
                },
            ) {
                let __r: Value<<T1 as PrefixIncrement>::PrefixIncrementResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PrefixIncrement::prefix_increment(
                    __r.as_pointer(),
                    __write.as_pointer().bind_lvalue(),
                );
                T2::assign_from(
                    {
                        let __r: Value<<T1 as Indirection>::IndirectionResult> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        Indirection::indirection(
                            __r.as_pointer(),
                            __write.as_pointer().bind_lvalue_const(),
                        );
                        RefCell::replace(&__r, ZeroInitialization::zero_init())
                    },
                    {
                        let __r: Value<<T1 as Indirection>::IndirectionResult> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        Indirection::indirection(
                            __r.as_pointer(),
                            __it.as_pointer().bind_lvalue_const(),
                        );
                        RefCell::replace(&__r, ZeroInitialization::zero_init())
                    },
                );
            }
            let __r: Value<<T1 as PrefixIncrement>::PrefixIncrementResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue());
        }
        let __r: Value<<T1 as PrefixIncrement>::PrefixIncrementResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PrefixIncrement::prefix_increment(__r.as_pointer(), __write.as_pointer().bind_lvalue());
        MoveConstructible::move_constructor(ret, __write.as_pointer().bind_rvalue());
    }
}

fn f12<
    T1: CppInputIterator<T3> + Indirection<IndirectionResult = LvalueRef<T3>>,
    T2: ByteRepr,
    T3: AssignableFrom<LvalueRef<Const<T2>>> + ByteRepr,
>(
    a0: T1,
    a1: T1,
    a2: Ptr<T2>,
) {
    let __it: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    while NotEqualComparable::is_not_equal(
        __it.as_pointer().bind_lvalue_const(),
        __last.as_pointer().bind_lvalue_const(),
    ) {
        T3::assign_from(
            {
                let __r: Value<<T1 as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(__r.as_pointer(), __it.as_pointer().bind_lvalue_const());
                RefCell::replace(&__r, ZeroInitialization::zero_init())
            },
            a2.clone().bind_lvalue_const(),
        );
        let __r: Value<<T1 as PrefixIncrement>::PrefixIncrementResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue());
    }
}

fn f13<T1: CppInputIterator<i8>>(a0: T1, a1: T1, a2: Ptr<::std::fs::File>) -> Ptr<::std::fs::File>
where
    i8: ConstructibleFrom<(<T1 as Indirection>::IndirectionResult,)>,
{
    let __it: Value<T1> = Rc::new(RefCell::new(a0));
    let __last: Value<T1> = Rc::new(RefCell::new(a1));
    let mut __bytes: Vec<u8> = Vec::new();
    while NotEqualComparable::is_not_equal(
        __it.as_pointer().bind_lvalue_const(),
        __last.as_pointer().bind_lvalue_const(),
    ) {
        let __c: Value<i8> = Rc::new(RefCell::new(0));
        <i8 as ConstructibleFrom<_>>::construct(
            __c.as_pointer(),
            ({
                let __r: Value<<T1 as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(__r.as_pointer(), __it.as_pointer().bind_lvalue_const());
                RefCell::replace(&__r, ZeroInitialization::zero_init())
            },),
        );
        __bytes.push(__c.as_pointer().read() as u8);
        let __r: Value<<T1 as PrefixIncrement>::PrefixIncrementResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PrefixIncrement::prefix_increment(__r.as_pointer(), __it.as_pointer().bind_lvalue());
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
        ({
            let __r: Value<<Ptr<T1> as Subscripting<isize>>::SubscriptingResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Subscripting::subscripting(
                __r.as_pointer(),
                __first.as_pointer().bind_lvalue_const(),
                __index.as_pointer().bind_lvalue_const(),
            );
            RefCell::replace(&__r, ZeroInitialization::zero_init())
        })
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
        {
            let __r: Value<<T1 as Subscripting<isize>>::SubscriptingResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Subscripting::subscripting(
                __r.as_pointer(),
                __first.as_pointer().bind_lvalue_const(),
                __index.as_pointer().bind_lvalue_const(),
            );
            RefCell::replace(&__r, ZeroInitialization::zero_init())
        }
    };
    let __random = std::hash::RandomState::new();
    for __i in (1..__n).rev() {
        let __j = (std::hash::BuildHasher::hash_one(&__random, __i) % (__i + 1) as u64) as isize;
        Swappable::swap(__at(__i), __at(__j));
    }
}
