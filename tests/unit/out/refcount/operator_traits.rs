extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Lt {
    #[offset(0)]
    pub v: i32,
}
impl Lt {
    pub fn operator_lt(this: Ptr<Self>, o: Ptr<Lt>) -> bool {
        return ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) });
    }
}
operators!(
    Lt,
    is_less = |__lhs, __rhs| { ({ Lt::operator_lt((__lhs).clone(), (__rhs).clone(),) }) },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Eq {
    #[offset(0)]
    pub v: i32,
}
impl Eq {
    pub fn operator_eq(this: Ptr<Self>, o: Ptr<Eq>) -> bool {
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
operators!(
    Eq,
    is_equal = |__lhs, __rhs| { ({ Eq::operator_eq((__lhs).clone(), (__rhs).clone(),) }) },
    is_not_equal = |__lhs, __rhs| { !({ Eq::operator_eq((__lhs).clone(), (__rhs).clone(),) }) },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Cmp {
    #[offset(0)]
    pub v: i32,
}
impl Cmp {
    pub fn operator_cmp(this: Ptr<Self>, o: Ptr<Cmp>) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.v)),
            &(o.with(|__s| __s.v)),
        ));
    }
    pub fn operator_eq(this: Ptr<Self>, o: Ptr<Cmp>) -> bool {
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
operators!(
    Cmp,
    is_equal = |__lhs, __rhs| { ({ Cmp::operator_eq((__lhs).clone(), (__rhs).clone(),) }) },
    is_not_equal = |__lhs, __rhs| { !({ Cmp::operator_eq((__lhs).clone(), (__rhs).clone(),) }) },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }))
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }))
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }))
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }))
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) })
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Free {
    #[offset(0)]
    pub v: i32,
}
operators!(
    Free,
    is_equal = |__lhs, __rhs| { ({ operator_eq_0((__lhs).clone(), (__rhs).clone(),) }) },
    is_not_equal = |__lhs, __rhs| { !({ operator_eq_0((__lhs).clone(), (__rhs).clone(),) }) },
    is_less = |__lhs, __rhs| { ({ operator_lt_1((__lhs).clone(), (__rhs).clone(),) }) },
);
pub fn operator_lt_1(a: Ptr<Free>, b: Ptr<Free>) -> bool {
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
pub fn operator_eq_0(a: Ptr<Free>, b: Ptr<Free>) -> bool {
    return ({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) });
}
pub fn operator_eq_2(a: Ptr<Wrapped_int_>, b: Ptr<Wrapped_int_>) -> bool {
    return ({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) });
}
pub fn operator_lt_3(a: Ptr<Wrapped_int_>, b: Ptr<Wrapped_int_>) -> bool {
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Wrapped_int_ {
    #[offset(0)]
    pub v: i32,
}
operators!(
    Wrapped_int_,
    is_equal = |__lhs, __rhs| { ({ operator_eq_2((__lhs).clone(), (__rhs).clone(),) }) },
    is_not_equal = |__lhs, __rhs| { !({ operator_eq_2((__lhs).clone(), (__rhs).clone(),) }) },
    is_less = |__lhs, __rhs| { ({ operator_lt_3((__lhs).clone(), (__rhs).clone(),) }) },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut w: Wrapped_int_ = Wrapped_int_ { v: 2 };
    assert!((w.v == 2));
    object!(lts, CxxVector<Lt>, |lts| {
        let __tmp_0: Value<CxxInitializerList<Lt>>;
        Constructor::constructor(
            (lts.clone()),
            (({
                __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new([
                    Lt { v: 3 },
                    Lt { v: 1 },
                    Lt { v: 2 },
                ])));
                __tmp_0.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    {
        let __tmp_1: Value<RandomAccessIterator<Lt>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_2: Value<RandomAccessIterator<Lt>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __first = ({
                (__tmp_1.as_pointer()).write(CxxVector::begin((lts.as_pointer()).bind_lvalue()));
                __tmp_1.as_pointer()
            })
            .bind_parameter_object();
            let __last = ({
                (__tmp_2.as_pointer()).write(CxxVector::end((lts.as_pointer()).bind_lvalue()));
                __tmp_2.as_pointer()
            })
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Lt> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        ((CxxVector::element((lts.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v) == 1)
            && (CxxVector::element((lts.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.v)
                == 2))
            && (CxxVector::element((lts.as_pointer()).bind_lvalue(), 2_usize).with(|__s| __s.v)
                == 3)
    );
    object!(eqs, CxxVector<Eq>, |eqs| {
        let __tmp_3: Value<CxxInitializerList<Eq>>;
        Constructor::constructor(
            (eqs.clone()),
            (({
                __tmp_3 = Rc::new(RefCell::new(CxxInitializerList::new([
                    Eq { v: 1 },
                    Eq { v: 2 },
                    Eq { v: 3 },
                ])));
                __tmp_3.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    let two: Value<Eq> = Rc::new(RefCell::new(Eq { v: 2 }));
    let nine: Value<Eq> = Rc::new(RefCell::new(Eq { v: 9 }));
    {
        let __tmp_5: Value<RandomAccessIterator<Eq>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_6: Value<RandomAccessIterator<Eq>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_4: Value<RandomAccessIterator<Eq>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(
            (Indirection::indirection(
                ({
                    {
                        let __it = ({
                            (__tmp_5.as_pointer())
                                .write(CxxVector::begin((eqs.as_pointer()).bind_lvalue()));
                            __tmp_5.as_pointer()
                        })
                        .bind_parameter_object();
                        let __last = ({
                            (__tmp_6.as_pointer())
                                .write(CxxVector::end((eqs.as_pointer()).bind_lvalue()));
                            __tmp_6.as_pointer()
                        })
                        .bind_parameter_object();
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                .as_pointer()
                                .bind_lvalue_const(),
                            two.as_pointer().clone().bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        MoveConstructible::move_constructor(
                            (__tmp_4.as_pointer()),
                            __it.as_pointer().bind_rvalue(),
                        );
                    };
                    __tmp_4.as_pointer()
                })
                .bind_lvalue_const()
            )
            .as_pointer()
            .with(|__s| __s.v)
                == 2)
        )
    };
    {
        let __tmp_9: Value<RandomAccessIterator<Eq>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_10: Value<RandomAccessIterator<Eq>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_8: Value<RandomAccessIterator<Eq>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_12: Value<RandomAccessIterator<Eq>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(match (
            {
                {
                    let __it = ({
                        (__tmp_9.as_pointer())
                            .write(CxxVector::begin((eqs.as_pointer()).bind_lvalue()));
                        __tmp_9.as_pointer()
                    })
                    .bind_parameter_object();
                    let __last = ({
                        (__tmp_10.as_pointer())
                            .write(CxxVector::end((eqs.as_pointer()).bind_lvalue()));
                        __tmp_10.as_pointer()
                    })
                    .bind_parameter_object();
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                            .as_pointer()
                            .bind_lvalue_const(),
                        nine.as_pointer().clone().bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    MoveConstructible::move_constructor(
                        (__tmp_8.as_pointer()),
                        __it.as_pointer().bind_rvalue(),
                    );
                };
                __tmp_8.as_pointer()
            },
            {
                (__tmp_12.as_pointer()).write(CxxVector::end((eqs.as_pointer()).bind_lvalue()));
                __tmp_12.as_pointer()
            },
        ) {
            (__tmp_7, __tmp_11) => {
                Cpp17EqualityComparable::is_equal(
                    ((__tmp_7).clone()).bind_lvalue_const(),
                    ((__tmp_11).clone()).bind_lvalue_const(),
                )
            }
        })
    };
    object!(cmps, CxxVector<Cmp>, |cmps| {
        let __tmp_13: Value<CxxInitializerList<Cmp>>;
        Constructor::constructor(
            (cmps.clone()),
            (({
                __tmp_13 = Rc::new(RefCell::new(CxxInitializerList::new([
                    Cmp { v: 3 },
                    Cmp { v: 1 },
                    Cmp { v: 2 },
                ])));
                __tmp_13.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    {
        let __tmp_14: Value<RandomAccessIterator<Cmp>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_15: Value<RandomAccessIterator<Cmp>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __first = ({
                (__tmp_14.as_pointer()).write(CxxVector::begin((cmps.as_pointer()).bind_lvalue()));
                __tmp_14.as_pointer()
            })
            .bind_parameter_object();
            let __last = ({
                (__tmp_15.as_pointer()).write(CxxVector::end((cmps.as_pointer()).bind_lvalue()));
                __tmp_15.as_pointer()
            })
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Cmp> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        (CxxVector::element((cmps.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v) == 1)
            && (CxxVector::element((cmps.as_pointer()).bind_lvalue(), 2_usize).with(|__s| __s.v)
                == 3)
    );
    let three: Value<Cmp> = Rc::new(RefCell::new(Cmp { v: 3 }));
    {
        let __tmp_17: Value<RandomAccessIterator<Cmp>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_18: Value<RandomAccessIterator<Cmp>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_16: Value<RandomAccessIterator<Cmp>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(
            (Indirection::indirection(
                ({
                    {
                        let __it = ({
                            (__tmp_17.as_pointer())
                                .write(CxxVector::begin((cmps.as_pointer()).bind_lvalue()));
                            __tmp_17.as_pointer()
                        })
                        .bind_parameter_object();
                        let __last = ({
                            (__tmp_18.as_pointer())
                                .write(CxxVector::end((cmps.as_pointer()).bind_lvalue()));
                            __tmp_18.as_pointer()
                        })
                        .bind_parameter_object();
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                .as_pointer()
                                .bind_lvalue_const(),
                            three.as_pointer().clone().bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        MoveConstructible::move_constructor(
                            (__tmp_16.as_pointer()),
                            __it.as_pointer().bind_rvalue(),
                        );
                    };
                    __tmp_16.as_pointer()
                })
                .bind_lvalue_const()
            )
            .as_pointer()
            .with(|__s| __s.v)
                == 3)
        )
    };
    object!(frees, CxxVector<Free>, |frees| {
        let __tmp_19: Value<CxxInitializerList<Free>>;
        Constructor::constructor(
            (frees.clone()),
            (({
                __tmp_19 = Rc::new(RefCell::new(CxxInitializerList::new([
                    Free { v: 2 },
                    Free { v: 1 },
                ])));
                __tmp_19.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    {
        let __tmp_20: Value<RandomAccessIterator<Free>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_21: Value<RandomAccessIterator<Free>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __first = ({
                (__tmp_20.as_pointer()).write(CxxVector::begin((frees.as_pointer()).bind_lvalue()));
                __tmp_20.as_pointer()
            })
            .bind_parameter_object();
            let __last = ({
                (__tmp_21.as_pointer()).write(CxxVector::end((frees.as_pointer()).bind_lvalue()));
                __tmp_21.as_pointer()
            })
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Free> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        (CxxVector::element((frees.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v) == 1)
    );
    let ftwo: Value<Free> = Rc::new(RefCell::new(Free { v: 2 }));
    {
        let __tmp_23: Value<RandomAccessIterator<Free>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_24: Value<RandomAccessIterator<Free>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_22: Value<RandomAccessIterator<Free>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(
            (Indirection::indirection(
                ({
                    {
                        let __it = ({
                            (__tmp_23.as_pointer())
                                .write(CxxVector::begin((frees.as_pointer()).bind_lvalue()));
                            __tmp_23.as_pointer()
                        })
                        .bind_parameter_object();
                        let __last = ({
                            (__tmp_24.as_pointer())
                                .write(CxxVector::end((frees.as_pointer()).bind_lvalue()));
                            __tmp_24.as_pointer()
                        })
                        .bind_parameter_object();
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                .as_pointer()
                                .bind_lvalue_const(),
                            ftwo.as_pointer().clone().bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        MoveConstructible::move_constructor(
                            (__tmp_22.as_pointer()),
                            __it.as_pointer().bind_rvalue(),
                        );
                    };
                    __tmp_22.as_pointer()
                })
                .bind_lvalue_const()
            )
            .as_pointer()
            .with(|__s| __s.v)
                == 2)
        )
    };
    let m: Value<Map<Lt, (Value<Lt>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    match (Rc::new(RefCell::new(Lt { v: 2 })).as_pointer(),) {
        (__tmp_25,) => ({ (*m.borrow_mut()).subscript_move(__tmp_25, || 0_i32) }),
    }
    .write(20);
    match (Rc::new(RefCell::new(Lt { v: 1 })).as_pointer(),) {
        (__tmp_26,) => ({ (*m.borrow_mut()).subscript_move(__tmp_26, || 0_i32) }),
    }
    .write(10);
    {
        let __tmp_27: Value<BidirectionalIterator<(Value<Lt>, Value<i32>)>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(
            ((*(*Indirection::indirection(
                ({
                    (__tmp_27.as_pointer()).write(
                        m.as_pointer()
                            .with(|__m: &Map<Lt, (Value<Lt>, Value<i32>)>| __m.begin()),
                    );
                    __tmp_27.as_pointer()
                })
                .bind_lvalue_const()
            )
            .as_pointer()
            .upgrade()
            .deref())
            .1
            .borrow())
                == 10)
        )
    };
    assert!(
        ((match (Rc::new(RefCell::new(Lt { v: 2 })).as_pointer(),) {
            (__tmp_28,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_28, || 0_i32) })
            }
        }
        .read())
            == 20)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
