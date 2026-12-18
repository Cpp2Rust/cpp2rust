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
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Lt>>) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) });
    }
}
operators!(
    Lt,
    is_less = |__lhs, __rhs| {
        ({
            Lt::operator_lt(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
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
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Eq>>) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
operators!(
    Eq,
    is_equal = |__lhs, __rhs| {
        ({
            Eq::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            Eq::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Cmp {
    #[offset(0)]
    pub v: i32,
}
impl Cmp {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Cmp>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.v)),
            &(o.with(|__s| __s.v)),
        ));
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Cmp>>) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
operators!(
    Cmp,
    is_equal = |__lhs, __rhs| {
        ({
            Cmp::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            Cmp::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                Cmp::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                Cmp::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                Cmp::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                Cmp::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({
            Cmp::operator_cmp(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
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
    is_equal = |__lhs, __rhs| {
        ({
            operator_eq_0(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            operator_eq_0(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            operator_lt_1(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn operator_lt_1(a: LvalueRef<Const<Free>>, b: LvalueRef<Const<Free>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
pub fn operator_eq_0(a: LvalueRef<Const<Free>>, b: LvalueRef<Const<Free>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) });
}
pub fn operator_eq_2(a: LvalueRef<Const<Wrapped_int_>>, b: LvalueRef<Const<Wrapped_int_>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) });
}
pub fn operator_lt_3(a: LvalueRef<Const<Wrapped_int_>>, b: LvalueRef<Const<Wrapped_int_>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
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
    is_equal = |__lhs, __rhs| {
        ({
            operator_eq_2(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            operator_eq_2(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            operator_lt_3(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut w: Wrapped_int_ = Wrapped_int_ { v: 2 };
    assert!((w.v == 2));
    object!(lts, (CxxVector<Lt>), |lts| Constructor::constructor(
        (lts.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([
                Lt { v: 3 },
                Lt { v: 1 },
                Lt { v: 2 },
            ]))))
            .decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<Lt> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<Lt> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_0,
                (__tmp_0.as_pointer()).write(CxxVector::begin((lts.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_1,
                (__tmp_1.as_pointer()).write(CxxVector::end((lts.as_pointer()).bind_lvalue()))
            ))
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
        (((CxxVector::element((lts.as_pointer()).bind_lvalue(), (0_usize)).with(|__s| __s.v)
            == 1)
            && (CxxVector::element((lts.as_pointer()).bind_lvalue(), (1_usize))
                .with(|__s| __s.v)
                == 2))
            && (CxxVector::element((lts.as_pointer()).bind_lvalue(), (2_usize)).with(|__s| __s.v)
                == 3))
    );
    object!(eqs, (CxxVector<Eq>), |eqs| Constructor::constructor(
        (eqs.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([
                Eq { v: 1 },
                Eq { v: 2 },
                Eq { v: 3 },
            ]))))
            .decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let two: Value<Eq> = Rc::new(RefCell::new(Eq { v: 2 }));
    let nine: Value<Eq> = Rc::new(RefCell::new(Eq { v: 9 }));
    {
        temporary!(__tmp_4: Value<RandomAccessIterator<Eq> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<Eq> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<Eq> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<Ptr< Eq > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_2,
                (__tmp_2.as_pointer()).write(
                    Indirection::indirection(
                        (temporary!(__tmp_3, {
                            let __it = (temporary!(
                                __tmp_4,
                                (__tmp_4.as_pointer())
                                    .write(CxxVector::begin((eqs.as_pointer()).bind_lvalue()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_5,
                                (__tmp_5.as_pointer())
                                    .write(CxxVector::end((eqs.as_pointer()).bind_lvalue()))
                            ))
                            .bind_parameter_object();
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                    .as_pointer()
                                    .bind_lvalue_const(),
                                (two.as_pointer()).clone().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (__tmp_3.as_pointer()),
                                __it.as_pointer().bind_rvalue(),
                            );
                        }))
                        .bind_lvalue_const()
                    )
                    .as_pointer()
                )
            )
            .read())
            .with(|__s| __s.v)
                == 2)
        )
    };
    {
        temporary!(__tmp_7: Value<RandomAccessIterator<Eq> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<Eq> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<Eq> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<Eq> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_6, {
                    let __it = (temporary!(
                        __tmp_7,
                        (__tmp_7.as_pointer())
                            .write(CxxVector::begin((eqs.as_pointer()).bind_lvalue()))
                    ))
                    .bind_parameter_object();
                    let __last = (temporary!(
                        __tmp_8,
                        (__tmp_8.as_pointer())
                            .write(CxxVector::end((eqs.as_pointer()).bind_lvalue()))
                    ))
                    .bind_parameter_object();
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                            .as_pointer()
                            .bind_lvalue_const(),
                        (nine.as_pointer()).clone().bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    MoveConstructible::move_constructor(
                        (__tmp_6.as_pointer()),
                        __it.as_pointer().bind_rvalue(),
                    );
                }))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_9,
                    (__tmp_9.as_pointer()).write(CxxVector::end((eqs.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    object!(cmps, (CxxVector<Cmp>), |cmps| Constructor::constructor(
        (cmps.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([
                Cmp { v: 3 },
                Cmp { v: 1 },
                Cmp { v: 2 },
            ]))))
            .decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_10: Value<RandomAccessIterator<Cmp> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<Cmp> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_10,
                (__tmp_10.as_pointer()).write(CxxVector::begin((cmps.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_11,
                (__tmp_11.as_pointer()).write(CxxVector::end((cmps.as_pointer()).bind_lvalue()))
            ))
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
        ((CxxVector::element((cmps.as_pointer()).bind_lvalue(), (0_usize)).with(|__s| __s.v) == 1)
            && (CxxVector::element((cmps.as_pointer()).bind_lvalue(), (2_usize))
                .with(|__s| __s.v)
                == 3))
    );
    let three: Value<Cmp> = Rc::new(RefCell::new(Cmp { v: 3 }));
    {
        temporary!(__tmp_14: Value<RandomAccessIterator<Cmp> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<Cmp> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<Cmp> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<Ptr< Cmp > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_12,
                (__tmp_12.as_pointer()).write(
                    Indirection::indirection(
                        (temporary!(__tmp_13, {
                            let __it = (temporary!(
                                __tmp_14,
                                (__tmp_14.as_pointer())
                                    .write(CxxVector::begin((cmps.as_pointer()).bind_lvalue()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_15,
                                (__tmp_15.as_pointer())
                                    .write(CxxVector::end((cmps.as_pointer()).bind_lvalue()))
                            ))
                            .bind_parameter_object();
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                    .as_pointer()
                                    .bind_lvalue_const(),
                                (three.as_pointer()).clone().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (__tmp_13.as_pointer()),
                                __it.as_pointer().bind_rvalue(),
                            );
                        }))
                        .bind_lvalue_const()
                    )
                    .as_pointer()
                )
            )
            .read())
            .with(|__s| __s.v)
                == 3)
        )
    };
    object!(frees, (CxxVector<Free>), |frees| Constructor::constructor(
        (frees.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([
                Free { v: 2 },
                Free { v: 1 },
            ]))))
            .decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_16: Value<RandomAccessIterator<Free> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<Free> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_16,
                (__tmp_16.as_pointer()).write(CxxVector::begin((frees.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_17,
                (__tmp_17.as_pointer()).write(CxxVector::end((frees.as_pointer()).bind_lvalue()))
            ))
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
        (CxxVector::element((frees.as_pointer()).bind_lvalue(), (0_usize)).with(|__s| __s.v) == 1)
    );
    let ftwo: Value<Free> = Rc::new(RefCell::new(Free { v: 2 }));
    {
        temporary!(__tmp_20: Value<RandomAccessIterator<Free> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<Free> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<Free> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<Ptr< Free > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_18,
                (__tmp_18.as_pointer()).write(
                    Indirection::indirection(
                        (temporary!(__tmp_19, {
                            let __it = (temporary!(
                                __tmp_20,
                                (__tmp_20.as_pointer())
                                    .write(CxxVector::begin((frees.as_pointer()).bind_lvalue()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_21,
                                (__tmp_21.as_pointer())
                                    .write(CxxVector::end((frees.as_pointer()).bind_lvalue()))
                            ))
                            .bind_parameter_object();
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                    .as_pointer()
                                    .bind_lvalue_const(),
                                (ftwo.as_pointer()).clone().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (__tmp_19.as_pointer()),
                                __it.as_pointer().bind_rvalue(),
                            );
                        }))
                        .bind_lvalue_const()
                    )
                    .as_pointer()
                )
            )
            .read())
            .with(|__s| __s.v)
                == 2)
        )
    };
    object!(m, (Map<Lt, (Value<Lt>, Value<i32>)>), |m| (m.clone())
        .write(Map::new()));
    {
        temporary!(__tmp_23: Value<Lt > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_23 = Rc::new(RefCell::new(Lt { v: 2 }))),) {
            (__tmp_22,) => ({ (*m.borrow_mut()).subscript_move((__tmp_22), || 0_i32) }),
        }
        .write(20)
    };
    {
        temporary!(__tmp_25: Value<Lt > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_25 = Rc::new(RefCell::new(Lt { v: 1 }))),) {
            (__tmp_24,) => ({ (*m.borrow_mut()).subscript_move((__tmp_24), || 0_i32) }),
        }
        .write(10)
    };
    {
        temporary!(__tmp_27: Value<BidirectionalIterator<(Value<Lt>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<Ptr< (Value<Lt>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((*(*(temporary!(
                __tmp_26,
                (__tmp_26.as_pointer()).write(
                    Indirection::indirection(
                        (temporary!(
                            __tmp_27,
                            (__tmp_27.as_pointer()).write(
                                (m.as_pointer())
                                    .with(|__m: &Map<Lt, (Value<Lt>, Value<i32>)>| __m.begin())
                            )
                        ))
                        .bind_lvalue_const()
                    )
                    .as_pointer()
                )
            )
            .read())
            .upgrade()
            .deref())
            .1
            .borrow())
                == 10)
        )
    };
    assert!(
        ((match ((Rc::new(RefCell::new(Lt { v: 2 }))).as_pointer(),) {
            (__tmp_28,) => {
                ({ (*m.borrow_mut()).subscript_move((__tmp_28), || 0_i32) })
            }
        }
        .read())
            == 20)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
