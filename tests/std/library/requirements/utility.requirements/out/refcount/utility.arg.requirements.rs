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
pub struct table28_equal_operator_Ticket {
    #[offset(0)]
    pub number: i32,
}
impl table28_equal_operator_Ticket {
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table28_equal_operator_Ticket>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.number) } == { other.with(|__s| __s.number) });
    }
}
operators!(
    table28_equal_operator_Ticket,
    is_equal = |__lhs, __rhs| {
        ({
            table28_equal_operator_Ticket::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            table28_equal_operator_Ticket::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn test_0() {
    object!(
        tickets,
        (CxxVector<table28_equal_operator_Ticket>),
        |tickets| Constructor::constructor(
            (tickets.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    table28_equal_operator_Ticket { number: 4 },
                    table28_equal_operator_Ticket { number: 4 },
                    table28_equal_operator_Ticket { number: 7 },
                    table28_equal_operator_Ticket { number: 9 },
                    table28_equal_operator_Ticket { number: 9 },
                ]))))
                .decay()),
                5
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_2: Value<table28_equal_operator_Ticket > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                let __v: Value<Ptr<table28_equal_operator_Ticket>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(
                    Indirection::indirection(
                        (temporary!(
                            __tmp_0,
                            match (temporary!(
                                __tmp_2 = Rc::new(RefCell::new(table28_equal_operator_Ticket {
                                    number: 7,
                                }))
                            ),)
                            {
                                (__tmp_1,) => {
                                    {
                                        let __it = (temporary!(
                                            __tmp_3,
                                            (__tmp_3.as_pointer()).write(CxxVector::begin(
                                                (tickets.as_pointer()).bind_lvalue()
                                            ))
                                        ))
                                        .bind_parameter_object();
                                        let __last = (temporary!(
                                            __tmp_4,
                                            (__tmp_4.as_pointer()).write(CxxVector::end(
                                                (tickets.as_pointer()).bind_lvalue()
                                            ))
                                        ))
                                        .bind_parameter_object();
                                        while NotEqualComparable::is_not_equal(
                                            __it.as_pointer().bind_lvalue_const(),
                                            __last.as_pointer().bind_lvalue_const(),
                                        ) && !Cpp17EqualityComparable::is_equal(
                                            Indirection::indirection(
                                                __it.as_pointer().bind_lvalue_const(),
                                            )
                                            .as_pointer()
                                            .bind_lvalue_const(),
                                            ((__tmp_1).clone()).clone().bind_lvalue_const(),
                                        ) {
                                            PrefixIncrement::prefix_increment(
                                                __it.as_pointer().bind_lvalue(),
                                            );
                                        }
                                        MoveConstructible::move_constructor(
                                            (__tmp_0.as_pointer()),
                                            __it.as_pointer().bind_rvalue(),
                                        );
                                    }
                                }
                            }
                        ))
                        .bind_lvalue_const(),
                    )
                    .as_pointer(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
            .with(|__s| __s.number)
                == 7)
        )
    };
    {
        temporary!(__tmp_7: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_5,
                    match (
                        (Rc::new(RefCell::new(table28_equal_operator_Ticket { number: 5 })))
                            .as_pointer(),
                    ) {
                        (__tmp_6,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_7,
                                    (__tmp_7.as_pointer()).write(CxxVector::begin(
                                        (tickets.as_pointer()).bind_lvalue()
                                    ))
                                ))
                                .bind_parameter_object();
                                let __last = (temporary!(
                                    __tmp_8,
                                    (__tmp_8.as_pointer()).write(CxxVector::end(
                                        (tickets.as_pointer()).bind_lvalue()
                                    ))
                                ))
                                .bind_parameter_object();
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    ((__tmp_6).clone()).clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                MoveConstructible::move_constructor(
                                    (__tmp_5.as_pointer()),
                                    __it.as_pointer().bind_rvalue(),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_9,
                    (__tmp_9.as_pointer())
                        .write(CxxVector::end((tickets.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    object!(
        last,
        (RandomAccessIterator<table28_equal_operator_Ticket>),
        |last| {
            temporary!(__tmp_10: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_11: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __it = (temporary!(
                    __tmp_10,
                    (__tmp_10.as_pointer())
                        .write(CxxVector::begin((tickets.as_pointer()).bind_lvalue()))
                ))
                .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_11,
                    (__tmp_11.as_pointer())
                        .write(CxxVector::end((tickets.as_pointer()).bind_lvalue()))
                ))
                .bind_parameter_object();
                if Cpp17EqualityComparable::is_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    MoveConstructible::move_constructor(
                        (last.clone()),
                        __last.as_pointer().bind_rvalue(),
                    );
                } else {
                    object!(
                        __write,
                        RandomAccessIterator<table28_equal_operator_Ticket>,
                        |__this| CopyConstructible::copy_constructor(
                            __this,
                            __it.as_pointer().bind_lvalue_const()
                        )
                    );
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
                    MoveConstructible::move_constructor(
                        (last.clone()),
                        __write.as_pointer().bind_rvalue(),
                    );
                }
            }
        }
    );
    assert!(
        (((CxxVector::element((tickets.as_pointer()).bind_lvalue(), (0_usize))
            .with(|__s| __s.number)
            == 4)
            && (CxxVector::element((tickets.as_pointer()).bind_lvalue(), (1_usize))
                .with(|__s| __s.number)
                == 7))
            && (CxxVector::element((tickets.as_pointer()).bind_lvalue(), (2_usize))
                .with(|__s| __s.number)
                == 9))
    );
    PrefixIncrement::prefix_increment((last.as_pointer()).bind_lvalue()).as_pointer();
    {
        temporary!(__tmp_12: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (NotEqualComparable::is_not_equal(
                (last.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_12,
                    (__tmp_12.as_pointer())
                        .write(CxxVector::end((tickets.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    PrefixIncrement::prefix_increment((last.as_pointer()).bind_lvalue()).as_pointer();
    {
        temporary!(__tmp_13: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (last.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_13,
                    (__tmp_13.as_pointer())
                        .write(CxxVector::end((tickets.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct table28_result_convertible_to_bool_Truth {
    #[offset(0)]
    pub value: bool,
}
impl table28_result_convertible_to_bool_Truth {
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_pointer();
        return this.with(|__s| __s.value);
    }
}
operators!(
    table28_result_convertible_to_bool_Truth,
    is_equal = |__lhs, __rhs| {
        ({
            (({
                table28_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__lhs).clone()))
            }) as i32)
        } == {
            (({
                table28_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__rhs).clone()))
            }) as i32)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({
            (({
                table28_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__lhs).clone()))
            }) as i32)
        } != {
            (({
                table28_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__rhs).clone()))
            }) as i32)
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            (({
                table28_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__lhs).clone()))
            }) as i32)
        } < {
            (({
                table28_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__rhs).clone()))
            }) as i32)
        })
    },
    is_greater = |__lhs, __rhs| {
        ({
            (({
                table28_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__lhs).clone()))
            }) as i32)
        } > {
            (({
                table28_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__rhs).clone()))
            }) as i32)
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({
            (({
                table28_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__lhs).clone()))
            }) as i32)
        } <= {
            (({
                table28_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__rhs).clone()))
            }) as i32)
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({
            (({
                table28_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__lhs).clone()))
            }) as i32)
        } >= {
            (({
                table28_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__rhs).clone()))
            }) as i32)
        })
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(({
                table28_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__lhs).clone()))
            }) as i32),
            &(({
                table28_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__rhs).clone()))
            }) as i32),
        ))
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table28_result_convertible_to_bool_Ticket {
    #[offset(0)]
    pub number: i32,
}
impl table28_result_convertible_to_bool_Ticket {
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table28_result_convertible_to_bool_Ticket>>,
    ) -> table28_result_convertible_to_bool_Truth {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return table28_result_convertible_to_bool_Truth {
            value: ({ this.with(|__s| __s.number) } == { other.with(|__s| __s.number) }),
        };
    }
}
operators!(
    table28_result_convertible_to_bool_Ticket,
    equal = |__return, __lhs, __rhs| -> table28_result_convertible_to_bool_Truth {
        __return.write(
            ({
                table28_result_convertible_to_bool_Ticket::operator_eq(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        );
    },
    is_equal = |__lhs, __rhs| {
        {
            temporary!(__tmp_14: Value<table28_result_convertible_to_bool_Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                table28_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind(temporary!(
                    __tmp_14 = Rc::new(RefCell::new(
                        ({
                            table28_result_convertible_to_bool_Ticket::operator_eq(
                                LvalueRef::bind((__lhs).clone()),
                                LvalueRef::bind((__rhs).clone()),
                            )
                        })
                    ))
                )))
            })
        }
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table28_result_convertible_to_bool_Badge {
    #[offset(0)]
    pub id: i32,
}
impl table28_result_convertible_to_bool_Badge {
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<i32>>,
    ) -> table28_result_convertible_to_bool_Truth {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return table28_result_convertible_to_bool_Truth {
            value: ({ this.with(|__s| __s.id) } == { (other.read()) }),
        };
    }
}
operators!(
    table28_result_convertible_to_bool_Badge,
    i32,
    equal = |__return, __lhs, __rhs| -> table28_result_convertible_to_bool_Truth {
        __return.write(
            ({
                table28_result_convertible_to_bool_Badge::operator_eq(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        );
    },
    is_equal = |__lhs, __rhs| {
        {
            temporary!(__tmp_15: Value<table28_result_convertible_to_bool_Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                table28_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind(temporary!(
                    __tmp_15 = Rc::new(RefCell::new(
                        ({
                            table28_result_convertible_to_bool_Badge::operator_eq(
                                LvalueRef::bind((__lhs).clone()),
                                LvalueRef::bind((__rhs).clone()),
                            )
                        })
                    ))
                )))
            })
        }
    },
);
pub fn test_1() {
    object!(
        tickets,
        (CxxVector<table28_result_convertible_to_bool_Ticket>),
        |tickets| Constructor::constructor(
            (tickets.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    table28_result_convertible_to_bool_Ticket { number: 4 },
                    table28_result_convertible_to_bool_Ticket { number: 7 },
                    table28_result_convertible_to_bool_Ticket { number: 9 },
                ]))))
                .decay()),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_18: Value<table28_result_convertible_to_bool_Ticket > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                let __v: Value<Ptr<table28_result_convertible_to_bool_Ticket>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(
                    Indirection::indirection(
                        (temporary!(
                            __tmp_16,
                            match (temporary!(
                                __tmp_18 = Rc::new(RefCell::new(
                                    table28_result_convertible_to_bool_Ticket { number: 9 }
                                ))
                            ),)
                            {
                                (__tmp_17,) => {
                                    {
                                        let __it = (temporary!(
                                            __tmp_19,
                                            (__tmp_19.as_pointer()).write(CxxVector::begin(
                                                (tickets.as_pointer()).bind_lvalue()
                                            ))
                                        ))
                                        .bind_parameter_object();
                                        let __last = (temporary!(
                                            __tmp_20,
                                            (__tmp_20.as_pointer()).write(CxxVector::end(
                                                (tickets.as_pointer()).bind_lvalue()
                                            ))
                                        ))
                                        .bind_parameter_object();
                                        while NotEqualComparable::is_not_equal(
                                            __it.as_pointer().bind_lvalue_const(),
                                            __last.as_pointer().bind_lvalue_const(),
                                        ) && !Cpp17EqualityComparable::is_equal(
                                            Indirection::indirection(
                                                __it.as_pointer().bind_lvalue_const(),
                                            )
                                            .as_pointer()
                                            .bind_lvalue_const(),
                                            ((__tmp_17).clone()).clone().bind_lvalue_const(),
                                        ) {
                                            PrefixIncrement::prefix_increment(
                                                __it.as_pointer().bind_lvalue(),
                                            );
                                        }
                                        MoveConstructible::move_constructor(
                                            (__tmp_16.as_pointer()),
                                            __it.as_pointer().bind_rvalue(),
                                        );
                                    }
                                }
                            }
                        ))
                        .bind_lvalue_const(),
                    )
                    .as_pointer(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
            .with(|__s| __s.number)
                == 9)
        )
    };
    {
        temporary!(__tmp_23: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_21,
                    match (
                        (Rc::new(RefCell::new(table28_result_convertible_to_bool_Ticket {
                            number: 5,
                        })))
                        .as_pointer(),
                    ) {
                        (__tmp_22,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_23,
                                    (__tmp_23.as_pointer()).write(CxxVector::begin(
                                        (tickets.as_pointer()).bind_lvalue()
                                    ))
                                ))
                                .bind_parameter_object();
                                let __last = (temporary!(
                                    __tmp_24,
                                    (__tmp_24.as_pointer()).write(CxxVector::end(
                                        (tickets.as_pointer()).bind_lvalue()
                                    ))
                                ))
                                .bind_parameter_object();
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    ((__tmp_22).clone()).clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                MoveConstructible::move_constructor(
                                    (__tmp_21.as_pointer()),
                                    __it.as_pointer().bind_rvalue(),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_25,
                    (__tmp_25.as_pointer())
                        .write(CxxVector::end((tickets.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    object!(
        badges,
        (CxxVector<table28_result_convertible_to_bool_Badge>),
        |badges| Constructor::constructor(
            (badges.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    table28_result_convertible_to_bool_Badge { id: 1 },
                    table28_result_convertible_to_bool_Badge { id: 2 },
                    table28_result_convertible_to_bool_Badge { id: 3 },
                ]))))
                .decay()),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_28: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                let __v: Value<Ptr<table28_result_convertible_to_bool_Badge>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(
                    Indirection::indirection(
                        (temporary!(
                            __tmp_26,
                            match (temporary!(__tmp_28 = Rc::new(RefCell::new(2))),) {
                                (__tmp_27,) => {
                                    {
                                        let __it = (temporary!(
                                            __tmp_29,
                                            (__tmp_29.as_pointer()).write(CxxVector::begin(
                                                (badges.as_pointer()).bind_lvalue()
                                            ))
                                        ))
                                        .bind_parameter_object();
                                        let __last = (temporary!(
                                            __tmp_30,
                                            (__tmp_30.as_pointer()).write(CxxVector::end(
                                                (badges.as_pointer()).bind_lvalue()
                                            ))
                                        ))
                                        .bind_parameter_object();
                                        while NotEqualComparable::is_not_equal(
                                            __it.as_pointer().bind_lvalue_const(),
                                            __last.as_pointer().bind_lvalue_const(),
                                        ) && !Cpp17EqualityComparable::is_equal(
                                            Indirection::indirection(
                                                __it.as_pointer().bind_lvalue_const(),
                                            )
                                            .as_pointer()
                                            .bind_lvalue_const(),
                                            ((__tmp_27).clone()).clone().bind_lvalue_const(),
                                        ) {
                                            PrefixIncrement::prefix_increment(
                                                __it.as_pointer().bind_lvalue(),
                                            );
                                        }
                                        MoveConstructible::move_constructor(
                                            (__tmp_26.as_pointer()),
                                            __it.as_pointer().bind_rvalue(),
                                        );
                                    }
                                }
                            }
                        ))
                        .bind_lvalue_const(),
                    )
                    .as_pointer(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
            .with(|__s| __s.id)
                == 2)
        )
    };
    {
        temporary!(__tmp_33: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_31,
                    match ((Rc::new(RefCell::new(8))).as_pointer(),) {
                        (__tmp_32,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_33,
                                    (__tmp_33.as_pointer()).write(CxxVector::begin(
                                        (badges.as_pointer()).bind_lvalue()
                                    ))
                                ))
                                .bind_parameter_object();
                                let __last = (temporary!(
                                    __tmp_34,
                                    (__tmp_34.as_pointer())
                                        .write(CxxVector::end((badges.as_pointer()).bind_lvalue()))
                                ))
                                .bind_parameter_object();
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    ((__tmp_32).clone()).clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                MoveConstructible::move_constructor(
                                    (__tmp_31.as_pointer()),
                                    __it.as_pointer().bind_rvalue(),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_35,
                    (__tmp_35.as_pointer())
                        .write(CxxVector::end((badges.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
}
thread_local!(
    pub static less_calls_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct table29_member_operator_Version {
    #[offset(0)]
    pub major: i32,
    #[offset(4)]
    pub minor: i32,
}
impl table29_member_operator_Version {
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table29_member_operator_Version>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        (*less_calls_2.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.major) } < { other.with(|__s| __s.major) })
            || (({ this.with(|__s| __s.major) } == { other.with(|__s| __s.major) })
                && ({ this.with(|__s| __s.minor) } < { other.with(|__s| __s.minor) }));
    }
}
operators!(
    table29_member_operator_Version,
    is_less = |__lhs, __rhs| {
        ({
            table29_member_operator_Version::operator_lt(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn test_3() {
    let old_version: Value<table29_member_operator_Version> =
        Rc::new(RefCell::new(table29_member_operator_Version {
            major: 1,
            minor: 4,
        }));
    let new_version: Value<table29_member_operator_Version> =
        Rc::new(RefCell::new(table29_member_operator_Version {
            major: 2,
            minor: 0,
        }));
    assert!(
        (if LessThanComparable::is_less(
            (old_version.as_pointer()).clone().bind_lvalue_const(),
            (new_version.as_pointer()).clone().bind_lvalue_const(),
        ) {
            (new_version.as_pointer())
        } else {
            (old_version.as_pointer())
        }
        .with(|__s| __s.major)
            == 2)
    );
    assert!(
        (if LessThanComparable::is_less(
            (new_version.as_pointer()).clone().bind_lvalue_const(),
            (old_version.as_pointer()).clone().bind_lvalue_const(),
        ) {
            (new_version.as_pointer())
        } else {
            (old_version.as_pointer())
        }
        .with(|__s| __s.major)
            == 1)
    );
    assert!((less_calls_2.with(|rc| *rc.borrow()) == 2));
    object!(
        versions,
        (CxxVector<table29_member_operator_Version>),
        |versions| Constructor::constructor(
            (versions.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    table29_member_operator_Version { major: 2, minor: 1 },
                    table29_member_operator_Version { major: 1, minor: 9 },
                    table29_member_operator_Version { major: 2, minor: 0 },
                ]))))
                .decay()),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_36: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_36,
                (__tmp_36.as_pointer())
                    .write(CxxVector::begin((versions.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_37,
                (__tmp_37.as_pointer())
                    .write(CxxVector::end((versions.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<table29_member_operator_Version> {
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
        ((CxxVector::element((versions.as_pointer()).bind_lvalue(), (0_usize))
            .with(|__s| __s.major)
            == 1)
            && (CxxVector::element((versions.as_pointer()).bind_lvalue(), (0_usize))
                .with(|__s| __s.minor)
                == 9))
    );
    assert!(
        ((CxxVector::element((versions.as_pointer()).bind_lvalue(), (1_usize))
            .with(|__s| __s.major)
            == 2)
            && (CxxVector::element((versions.as_pointer()).bind_lvalue(), (1_usize))
                .with(|__s| __s.minor)
                == 0))
    );
    assert!(
        ((CxxVector::element((versions.as_pointer()).bind_lvalue(), (2_usize))
            .with(|__s| __s.major)
            == 2)
            && (CxxVector::element((versions.as_pointer()).bind_lvalue(), (2_usize))
                .with(|__s| __s.minor)
                == 1))
    );
    {
        temporary!(__tmp_39: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                let __v: Value<Ptr<table29_member_operator_Version>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(
                    Indirection::indirection(
                        (temporary!(__tmp_38, {
                            let __it = (temporary!(
                                __tmp_39,
                                (__tmp_39.as_pointer())
                                    .write(CxxVector::begin((versions.as_pointer()).bind_lvalue()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_40,
                                (__tmp_40.as_pointer())
                                    .write(CxxVector::end((versions.as_pointer()).bind_lvalue()))
                            ))
                            .bind_parameter_object();
                            object!(
                                __best,
                                RandomAccessIterator<table29_member_operator_Version>,
                                |__this| CopyConstructible::copy_constructor(
                                    __this,
                                    __it.as_pointer().bind_lvalue_const()
                                )
                            );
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
                                        Indirection::indirection(
                                            __best.as_pointer().bind_lvalue_const(),
                                        )
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        )
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            __best.as_pointer().bind_lvalue(),
                                            __it.as_pointer().bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                            }
                            MoveConstructible::move_constructor(
                                (__tmp_38.as_pointer()),
                                __best.as_pointer().bind_rvalue(),
                            );
                        }))
                        .bind_lvalue_const(),
                    )
                    .as_pointer(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
            .with(|__s| __s.minor)
                == 1)
        )
    };
    object!(
        downloads,
        (
            Map<
                table29_member_operator_Version,
                (Value<table29_member_operator_Version>, Value<i32>),
            >
        ),
        |downloads| (downloads.clone()).write(Map::new())
    );
    match (new_version.as_pointer(),) {
        (__tmp_41,) => ({ (*downloads.borrow_mut()).subscript((__tmp_41), || 0_i32) }),
    }
    .write(7);
    match (old_version.as_pointer(),) {
        (__tmp_42,) => ({ (*downloads.borrow_mut()).subscript((__tmp_42), || 0_i32) }),
    }
    .write(3);
    {
        match (new_version.as_pointer(),) {
            (__tmp_43,) => ({ (*downloads.borrow_mut()).subscript((__tmp_43), || 0_i32) }),
        }
        .with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        ({
            ({
                let __v: Value<usize> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write((*downloads.borrow()).len());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            } == 2_usize)
        })
    );
    {
        temporary!(__tmp_44: Value<BidirectionalIterator<(Value<table29_member_operator_Version>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((*(*{
                let __v: Value<Ptr<(Value<table29_member_operator_Version>, Value<i32>)>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(
                    Indirection::indirection(
                        (temporary!(
                            __tmp_44,
                            (__tmp_44.as_pointer()).write((downloads.as_pointer()).with(
                                |__m: &Map<
                                    table29_member_operator_Version,
                                    (Value<table29_member_operator_Version>, Value<i32>),
                                >| __m.begin()
                            ))
                        ))
                        .bind_lvalue_const(),
                    )
                    .as_pointer(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
            .upgrade()
            .deref())
            .1
            .borrow())
                == 3)
        )
    };
    assert!(
        ((match (new_version.as_pointer(),) {
            (__tmp_45,) => {
                ({ (*downloads.borrow_mut()).subscript((__tmp_45), || 0_i32) })
            }
        }
        .read())
            == 8)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Weight {
    #[offset(0)]
    pub grams: i32,
}
impl table29_other_operator_shapes_Weight {
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        mut other: table29_other_operator_shapes_Weight,
    ) -> bool {
        let this = this.as_pointer();
        return (this.with(|__s| __s.grams) < other.grams);
    }
}
operators!(
    table29_other_operator_shapes_Weight,
    is_less = |__lhs, __rhs| {
        ({
            table29_other_operator_shapes_Weight::operator_lt(LvalueRef::bind((__lhs).clone()), {
                (*__rhs.upgrade().deref())
            })
        })
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Height {
    #[offset(0)]
    pub millimeters: i32,
}
operators!(
    table29_other_operator_shapes_Height,
    is_less = |__lhs, __rhs| {
        ({
            operator_lt_4(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn operator_lt_4(
    lhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
    rhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
) -> bool {
    let lhs = lhs.as_pointer();
    let rhs = rhs.as_pointer();
    return ({ lhs.with(|__s| __s.millimeters) } < { rhs.with(|__s| __s.millimeters) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Depth {
    #[offset(0)]
    pub millimeters: i32,
}
impl table29_other_operator_shapes_Depth {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.millimeters)),
            &(other.with(|__s| __s.millimeters)),
        ));
    }
}
operators!(
    table29_other_operator_shapes_Depth,
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                table29_other_operator_shapes_Depth::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                table29_other_operator_shapes_Depth::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                table29_other_operator_shapes_Depth::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                table29_other_operator_shapes_Depth::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Length {
    #[offset(0)]
    pub meters: i32,
}
impl table29_other_operator_shapes_Length {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        {
            let cmp: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                    &(this.with(|__s| __s.meters)),
                    &(_a0.with(|__s| __s.meters)),
                )),
            ));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({ this.with(|__s| __s.meters) } == { _a0.with(|__s| __s.meters) });
    }
}
operators!(
    table29_other_operator_shapes_Length,
    is_equal = |__lhs, __rhs| {
        ({
            table29_other_operator_shapes_Length::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            table29_other_operator_shapes_Length::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                table29_other_operator_shapes_Length::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                table29_other_operator_shapes_Length::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                table29_other_operator_shapes_Length::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                table29_other_operator_shapes_Length::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({
            table29_other_operator_shapes_Length::operator_cmp(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn test_5() {
    assert!(
        (match (
            (Rc::new(RefCell::new(table29_other_operator_shapes_Weight {
                grams: 3,
            })))
            .as_pointer(),
            (Rc::new(RefCell::new(table29_other_operator_shapes_Weight {
                grams: 5,
            })))
            .as_pointer(),
        ) {
            (__tmp_46, __tmp_47) => {
                if LessThanComparable::is_less(
                    ((__tmp_46).clone()).clone().bind_lvalue_const(),
                    ((__tmp_47).clone()).clone().bind_lvalue_const(),
                ) {
                    ((__tmp_47).clone())
                } else {
                    ((__tmp_46).clone())
                }
            }
        }
        .with(|__s| __s.grams)
            == 5)
    );
    assert!(
        (match (
            (Rc::new(RefCell::new(table29_other_operator_shapes_Height {
                millimeters: 30,
            })))
            .as_pointer(),
            (Rc::new(RefCell::new(table29_other_operator_shapes_Height {
                millimeters: 50,
            })))
            .as_pointer(),
        ) {
            (__tmp_48, __tmp_49) => {
                if LessThanComparable::is_less(
                    ((__tmp_49).clone()).clone().bind_lvalue_const(),
                    ((__tmp_48).clone()).clone().bind_lvalue_const(),
                ) {
                    ((__tmp_49).clone())
                } else {
                    ((__tmp_48).clone())
                }
            }
        }
        .with(|__s| __s.millimeters)
            == 30)
    );
    assert!(
        (match (
            (Rc::new(RefCell::new(table29_other_operator_shapes_Depth {
                millimeters: 7,
            })))
            .as_pointer(),
            (Rc::new(RefCell::new(table29_other_operator_shapes_Depth {
                millimeters: 4,
            })))
            .as_pointer(),
        ) {
            (__tmp_50, __tmp_51) => {
                if LessThanComparable::is_less(
                    ((__tmp_50).clone()).clone().bind_lvalue_const(),
                    ((__tmp_51).clone()).clone().bind_lvalue_const(),
                ) {
                    ((__tmp_51).clone())
                } else {
                    ((__tmp_50).clone())
                }
            }
        }
        .with(|__s| __s.millimeters)
            == 7)
    );
    assert!(
        (match (
            (Rc::new(RefCell::new(table29_other_operator_shapes_Length {
                meters: 2,
            })))
            .as_pointer(),
            (Rc::new(RefCell::new(table29_other_operator_shapes_Length {
                meters: 9,
            })))
            .as_pointer(),
        ) {
            (__tmp_52, __tmp_53) => {
                if LessThanComparable::is_less(
                    ((__tmp_53).clone()).clone().bind_lvalue_const(),
                    ((__tmp_52).clone()).clone().bind_lvalue_const(),
                ) {
                    ((__tmp_53).clone())
                } else {
                    ((__tmp_52).clone())
                }
            }
        }
        .with(|__s| __s.meters)
            == 2)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct table29_result_convertible_to_bool_Truth {
    #[offset(0)]
    pub value: bool,
}
impl table29_result_convertible_to_bool_Truth {
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_pointer();
        return this.with(|__s| __s.value);
    }
}
operators!(
    table29_result_convertible_to_bool_Truth,
    is_equal = |__lhs, __rhs| {
        ({
            (({
                table29_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__lhs).clone()))
            }) as i32)
        } == {
            (({
                table29_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__rhs).clone()))
            }) as i32)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({
            (({
                table29_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__lhs).clone()))
            }) as i32)
        } != {
            (({
                table29_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__rhs).clone()))
            }) as i32)
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            (({
                table29_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__lhs).clone()))
            }) as i32)
        } < {
            (({
                table29_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__rhs).clone()))
            }) as i32)
        })
    },
    is_greater = |__lhs, __rhs| {
        ({
            (({
                table29_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__lhs).clone()))
            }) as i32)
        } > {
            (({
                table29_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__rhs).clone()))
            }) as i32)
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({
            (({
                table29_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__lhs).clone()))
            }) as i32)
        } <= {
            (({
                table29_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__rhs).clone()))
            }) as i32)
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({
            (({
                table29_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__lhs).clone()))
            }) as i32)
        } >= {
            (({
                table29_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__rhs).clone()))
            }) as i32)
        })
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(({
                table29_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__lhs).clone()))
            }) as i32),
            &(({
                table29_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind((__rhs).clone()))
            }) as i32),
        ))
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table29_result_convertible_to_bool_Priority {
    #[offset(0)]
    pub level: i32,
}
impl table29_result_convertible_to_bool_Priority {
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
    ) -> table29_result_convertible_to_bool_Truth {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return table29_result_convertible_to_bool_Truth {
            value: ({ this.with(|__s| __s.level) } < { other.with(|__s| __s.level) }),
        };
    }
}
operators!(
    table29_result_convertible_to_bool_Priority,
    less = |__return, __lhs, __rhs| -> table29_result_convertible_to_bool_Truth {
        __return.write(
            ({
                table29_result_convertible_to_bool_Priority::operator_lt(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        );
    },
    is_less = |__lhs, __rhs| {
        {
            temporary!(__tmp_54: Value<table29_result_convertible_to_bool_Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                table29_result_convertible_to_bool_Truth::to_bool(LvalueRef::bind(temporary!(
                    __tmp_54 = Rc::new(RefCell::new(
                        ({
                            table29_result_convertible_to_bool_Priority::operator_lt(
                                LvalueRef::bind((__lhs).clone()),
                                LvalueRef::bind((__rhs).clone()),
                            )
                        })
                    ))
                )))
            })
        }
    },
);
pub fn test_6() {
    assert!(
        (match (
            (Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                level: 2,
            })))
            .as_pointer(),
            (Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                level: 6,
            })))
            .as_pointer(),
        ) {
            (__tmp_55, __tmp_56) => {
                if LessThanComparable::is_less(
                    ((__tmp_55).clone()).clone().bind_lvalue_const(),
                    ((__tmp_56).clone()).clone().bind_lvalue_const(),
                ) {
                    ((__tmp_56).clone())
                } else {
                    ((__tmp_55).clone())
                }
            }
        }
        .with(|__s| __s.level)
            == 6)
    );
    assert!(
        (match (
            (Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                level: 2,
            })))
            .as_pointer(),
            (Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                level: 6,
            })))
            .as_pointer(),
        ) {
            (__tmp_57, __tmp_58) => {
                if LessThanComparable::is_less(
                    ((__tmp_58).clone()).clone().bind_lvalue_const(),
                    ((__tmp_57).clone()).clone().bind_lvalue_const(),
                ) {
                    ((__tmp_58).clone())
                } else {
                    ((__tmp_57).clone())
                }
            }
        }
        .with(|__s| __s.level)
            == 2)
    );
    object!(
        priorities,
        (CxxVector<table29_result_convertible_to_bool_Priority>),
        |priorities| Constructor::constructor(
            (priorities.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    table29_result_convertible_to_bool_Priority { level: 5 },
                    table29_result_convertible_to_bool_Priority { level: 1 },
                    table29_result_convertible_to_bool_Priority { level: 3 },
                ]))))
                .decay()),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_59: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_60: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_59,
                (__tmp_59.as_pointer())
                    .write(CxxVector::begin((priorities.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_60,
                (__tmp_60.as_pointer())
                    .write(CxxVector::end((priorities.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<table29_result_convertible_to_bool_Priority> {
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
        (CxxVector::element((priorities.as_pointer()).bind_lvalue(), (0_usize))
            .with(|__s| __s.level)
            == 1)
    );
    assert!(
        (CxxVector::element((priorities.as_pointer()).bind_lvalue(), (1_usize))
            .with(|__s| __s.level)
            == 3)
    );
    assert!(
        (CxxVector::element((priorities.as_pointer()).bind_lvalue(), (2_usize))
            .with(|__s| __s.level)
            == 5)
    );
    {
        temporary!(__tmp_62: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_63: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_61: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                let __v: Value<Ptr<table29_result_convertible_to_bool_Priority>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(
                    Indirection::indirection(
                        (temporary!(__tmp_61, {
                            let __it = (temporary!(
                                __tmp_62,
                                (__tmp_62.as_pointer()).write(CxxVector::begin(
                                    (priorities.as_pointer()).bind_lvalue()
                                ))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_63,
                                (__tmp_63.as_pointer())
                                    .write(CxxVector::end((priorities.as_pointer()).bind_lvalue()))
                            ))
                            .bind_parameter_object();
                            object!(
                                __best,
                                RandomAccessIterator<table29_result_convertible_to_bool_Priority>,
                                |__this| CopyConstructible::copy_constructor(
                                    __this,
                                    __it.as_pointer().bind_lvalue_const()
                                )
                            );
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
                                        Indirection::indirection(
                                            __best.as_pointer().bind_lvalue_const(),
                                        )
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        )
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            __best.as_pointer().bind_lvalue(),
                                            __it.as_pointer().bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                            }
                            MoveConstructible::move_constructor(
                                (__tmp_61.as_pointer()),
                                __best.as_pointer().bind_rvalue(),
                            );
                        }))
                        .bind_lvalue_const(),
                    )
                    .as_pointer(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
            .with(|__s| __s.level)
                == 5)
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct pairs_spec_p3_members_order_pairs_Rank {
    #[offset(0)]
    pub value: i32,
}
impl pairs_spec_p3_members_order_pairs_Rank {
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.value) } < { other.with(|__s| __s.value) });
    }
}
operators!(
    pairs_spec_p3_members_order_pairs_Rank,
    is_less = |__lhs, __rhs| {
        ({
            pairs_spec_p3_members_order_pairs_Rank::operator_lt(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn test_7() {
    object!(
        low,
        ((Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)),
        |low| (low.clone()).write((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 1 })
            )),
            Rc::new(RefCell::new((9)))
        ))
    );
    object!(
        high,
        ((Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)),
        |high| (high.clone()).write((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 2 })
            )),
            Rc::new(RefCell::new((0)))
        ))
    );
    object!(
        high_later,
        ((Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)),
        |high_later| (high_later.clone()).write((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 2 })
            )),
            Rc::new(RefCell::new((5)))
        ))
    );
    assert!(
        (LessThanComparable::is_less(
            (low.as_pointer()).bind_lvalue_const(),
            (high.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (LessThanComparable::is_less(
            (high.as_pointer()).bind_lvalue_const(),
            (high_later.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (LessThanComparable::is_less(
            (low.as_pointer()).bind_lvalue_const(),
            (high_later.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!LessThanComparable::is_less(
            (high.as_pointer()).bind_lvalue_const(),
            (low.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!LessThanComparable::is_less(
            (high_later.as_pointer()).bind_lvalue_const(),
            (high.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!(LessThanComparable::is_less(
            (high.as_pointer()).bind_lvalue_const(),
            (low.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        ({
            ((*(*if LessThanComparable::is_less(
                (low.as_pointer()).clone().bind_lvalue_const(),
                (high.as_pointer()).clone().bind_lvalue_const(),
            ) {
                (high.as_pointer())
            } else {
                (low.as_pointer())
            }
            .upgrade()
            .deref())
            .1
            .borrow())
                == 0)
        })
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_3() });
    ({ test_5() });
    ({ test_6() });
    ({ test_7() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = less_calls_2.with(|_| ());
}
