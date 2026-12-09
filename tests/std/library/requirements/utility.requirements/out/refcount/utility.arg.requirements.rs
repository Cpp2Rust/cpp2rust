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
    pub fn operator_eq(this: Ptr<Self>, other: Ptr<table28_equal_operator_Ticket>) -> bool {
        return ({ this.with(|__s| __s.number) } == { other.with(|__s| __s.number) });
    }
}
operators!(
    table28_equal_operator_Ticket,
    is_equal = |__lhs, __rhs| {
        ({ table28_equal_operator_Ticket::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
    is_not_equal = |__lhs, __rhs| {
        !({ table28_equal_operator_Ticket::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
);
pub fn test_0() {
    object!(
        tickets,
        CxxVector<table28_equal_operator_Ticket>,
        |tickets| {
            let __tmp_0: Value<CxxInitializerList<table28_equal_operator_Ticket>>;
            Constructor::constructor(
                (tickets.clone()),
                (({
                    __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new([
                        table28_equal_operator_Ticket { number: 4 },
                        table28_equal_operator_Ticket { number: 4 },
                        table28_equal_operator_Ticket { number: 7 },
                        table28_equal_operator_Ticket { number: 9 },
                        table28_equal_operator_Ticket { number: 9 },
                    ])));
                    __tmp_0.as_pointer()
                })
                .bind_parameter_object(),),
            )
        }
    );
    {
        let __tmp_2: Value<RandomAccessIterator<table28_equal_operator_Ticket>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_3: Value<RandomAccessIterator<table28_equal_operator_Ticket>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_1: Value<RandomAccessIterator<table28_equal_operator_Ticket>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(
            (Indirection::indirection(
                ({
                    ({
                        let __tmp_4: Value<table28_equal_operator_Ticket> =
                            Rc::new(RefCell::new(table28_equal_operator_Ticket { number: 7 }));
                        {
                            let __it = ({
                                (__tmp_2.as_pointer())
                                    .write(CxxVector::begin((tickets.as_pointer()).bind_lvalue()));
                                __tmp_2.as_pointer()
                            })
                            .bind_parameter_object();
                            let __last = ({
                                (__tmp_3.as_pointer())
                                    .write(CxxVector::end((tickets.as_pointer()).bind_lvalue()));
                                __tmp_3.as_pointer()
                            })
                            .bind_parameter_object();
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                    .as_pointer()
                                    .bind_lvalue_const(),
                                (__tmp_4.as_pointer()).clone().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (__tmp_1.as_pointer()),
                                __it.as_pointer().bind_rvalue(),
                            );
                        }
                    });
                    __tmp_1.as_pointer()
                })
                .bind_lvalue_const()
            )
            .as_pointer()
            .with(|__s| __s.number)
                == 7)
        )
    };
    {
        let __tmp_7: Value<RandomAccessIterator<table28_equal_operator_Ticket>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_8: Value<RandomAccessIterator<table28_equal_operator_Ticket>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_6: Value<RandomAccessIterator<table28_equal_operator_Ticket>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_11: Value<RandomAccessIterator<table28_equal_operator_Ticket>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(match (
            {
                ({
                    let __tmp_9: Value<table28_equal_operator_Ticket> =
                        Rc::new(RefCell::new(table28_equal_operator_Ticket { number: 5 }));
                    {
                        let __it = ({
                            (__tmp_7.as_pointer())
                                .write(CxxVector::begin((tickets.as_pointer()).bind_lvalue()));
                            __tmp_7.as_pointer()
                        })
                        .bind_parameter_object();
                        let __last = ({
                            (__tmp_8.as_pointer())
                                .write(CxxVector::end((tickets.as_pointer()).bind_lvalue()));
                            __tmp_8.as_pointer()
                        })
                        .bind_parameter_object();
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                .as_pointer()
                                .bind_lvalue_const(),
                            (__tmp_9.as_pointer()).clone().bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        MoveConstructible::move_constructor(
                            (__tmp_6.as_pointer()),
                            __it.as_pointer().bind_rvalue(),
                        );
                    }
                });
                __tmp_6.as_pointer()
            },
            {
                (__tmp_11.as_pointer()).write(CxxVector::end((tickets.as_pointer()).bind_lvalue()));
                __tmp_11.as_pointer()
            },
        ) {
            (__tmp_5, __tmp_10) => {
                Cpp17EqualityComparable::is_equal(
                    ((__tmp_5).clone()).bind_lvalue_const(),
                    ((__tmp_10).clone()).bind_lvalue_const(),
                )
            }
        })
    };
    object!(
        last,
        RandomAccessIterator<table28_equal_operator_Ticket>,
        |last| {
            let __tmp_12: Value<RandomAccessIterator<table28_equal_operator_Ticket>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            let __tmp_13: Value<RandomAccessIterator<table28_equal_operator_Ticket>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __it = ({
                    (__tmp_12.as_pointer())
                        .write(CxxVector::begin((tickets.as_pointer()).bind_lvalue()));
                    __tmp_12.as_pointer()
                })
                .bind_parameter_object();
                let __last = ({
                    (__tmp_13.as_pointer())
                        .write(CxxVector::end((tickets.as_pointer()).bind_lvalue()));
                    __tmp_13.as_pointer()
                })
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
        ((CxxVector::element((tickets.as_pointer()).bind_lvalue(), 0_usize)
            .with(|__s| __s.number)
            == 4)
            && (CxxVector::element((tickets.as_pointer()).bind_lvalue(), 1_usize)
                .with(|__s| __s.number)
                == 7))
            && (CxxVector::element((tickets.as_pointer()).bind_lvalue(), 2_usize)
                .with(|__s| __s.number)
                == 9)
    );
    PrefixIncrement::prefix_increment((last.as_pointer()).bind_lvalue()).as_pointer();
    {
        let __tmp_14: Value<RandomAccessIterator<table28_equal_operator_Ticket>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(NotEqualComparable::is_not_equal(
            (last.as_pointer()).bind_lvalue_const(),
            ({
                (__tmp_14.as_pointer()).write(CxxVector::end((tickets.as_pointer()).bind_lvalue()));
                __tmp_14.as_pointer()
            })
            .bind_lvalue_const()
        ))
    };
    PrefixIncrement::prefix_increment((last.as_pointer()).bind_lvalue()).as_pointer();
    {
        let __tmp_16: Value<RandomAccessIterator<table28_equal_operator_Ticket>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(match ({
            (__tmp_16.as_pointer()).write(CxxVector::end((tickets.as_pointer()).bind_lvalue()));
            __tmp_16.as_pointer()
        },)
        {
            (__tmp_15,) => {
                Cpp17EqualityComparable::is_equal(
                    (last.as_pointer()).bind_lvalue_const(),
                    ((__tmp_15).clone()).bind_lvalue_const(),
                )
            }
        })
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct table28_result_convertible_to_bool_Truth {
    #[offset(0)]
    pub value: bool,
}
impl table28_result_convertible_to_bool_Truth {
    pub fn to_bool(this: Ptr<Self>) -> bool {
        return this.with(|__s| __s.value);
    }
}
operators!(
    table28_result_convertible_to_bool_Truth,
    is_equal = |__lhs, __rhs| {
        ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } == {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } != {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_less = |__lhs, __rhs| {
        ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } < {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_greater = |__lhs, __rhs| {
        ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } > {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } <= {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({ (({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } >= {
            (({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(({ table28_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32),
            &(({ table28_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32),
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
        this: Ptr<Self>,
        other: Ptr<table28_result_convertible_to_bool_Ticket>,
    ) -> table28_result_convertible_to_bool_Truth {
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
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    },
    is_equal = |__lhs, __rhs| {
        ({
            table28_result_convertible_to_bool_Truth::to_bool(
                Rc::new(RefCell::new(
                    ({
                        table28_result_convertible_to_bool_Ticket::operator_eq(
                            (__lhs).clone(),
                            (__rhs).clone(),
                        )
                    }),
                ))
                .as_pointer(),
            )
        })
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
        this: Ptr<Self>,
        other: Ptr<i32>,
    ) -> table28_result_convertible_to_bool_Truth {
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
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    },
    is_equal = |__lhs, __rhs| {
        ({
            table28_result_convertible_to_bool_Truth::to_bool(
                Rc::new(RefCell::new(
                    ({
                        table28_result_convertible_to_bool_Badge::operator_eq(
                            (__lhs).clone(),
                            (__rhs).clone(),
                        )
                    }),
                ))
                .as_pointer(),
            )
        })
    },
);
pub fn test_1() {
    object!(
        tickets,
        CxxVector<table28_result_convertible_to_bool_Ticket>,
        |tickets| {
            let __tmp_17: Value<CxxInitializerList<table28_result_convertible_to_bool_Ticket>>;
            Constructor::constructor(
                (tickets.clone()),
                (({
                    __tmp_17 = Rc::new(RefCell::new(CxxInitializerList::new([
                        table28_result_convertible_to_bool_Ticket { number: 4 },
                        table28_result_convertible_to_bool_Ticket { number: 7 },
                        table28_result_convertible_to_bool_Ticket { number: 9 },
                    ])));
                    __tmp_17.as_pointer()
                })
                .bind_parameter_object(),),
            )
        }
    );
    {
        let __tmp_19: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_20: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_18: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(
            (Indirection::indirection(
                ({
                    ({
                        let __tmp_21: Value<table28_result_convertible_to_bool_Ticket> =
                            Rc::new(RefCell::new(table28_result_convertible_to_bool_Ticket {
                                number: 9,
                            }));
                        {
                            let __it = ({
                                (__tmp_19.as_pointer())
                                    .write(CxxVector::begin((tickets.as_pointer()).bind_lvalue()));
                                __tmp_19.as_pointer()
                            })
                            .bind_parameter_object();
                            let __last = ({
                                (__tmp_20.as_pointer())
                                    .write(CxxVector::end((tickets.as_pointer()).bind_lvalue()));
                                __tmp_20.as_pointer()
                            })
                            .bind_parameter_object();
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                    .as_pointer()
                                    .bind_lvalue_const(),
                                (__tmp_21.as_pointer()).clone().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (__tmp_18.as_pointer()),
                                __it.as_pointer().bind_rvalue(),
                            );
                        }
                    });
                    __tmp_18.as_pointer()
                })
                .bind_lvalue_const()
            )
            .as_pointer()
            .with(|__s| __s.number)
                == 9)
        )
    };
    {
        let __tmp_24: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_25: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_23: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_28: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(match (
            {
                ({
                    let __tmp_26: Value<table28_result_convertible_to_bool_Ticket> =
                        Rc::new(RefCell::new(table28_result_convertible_to_bool_Ticket {
                            number: 5,
                        }));
                    {
                        let __it = ({
                            (__tmp_24.as_pointer())
                                .write(CxxVector::begin((tickets.as_pointer()).bind_lvalue()));
                            __tmp_24.as_pointer()
                        })
                        .bind_parameter_object();
                        let __last = ({
                            (__tmp_25.as_pointer())
                                .write(CxxVector::end((tickets.as_pointer()).bind_lvalue()));
                            __tmp_25.as_pointer()
                        })
                        .bind_parameter_object();
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                .as_pointer()
                                .bind_lvalue_const(),
                            (__tmp_26.as_pointer()).clone().bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        MoveConstructible::move_constructor(
                            (__tmp_23.as_pointer()),
                            __it.as_pointer().bind_rvalue(),
                        );
                    }
                });
                __tmp_23.as_pointer()
            },
            {
                (__tmp_28.as_pointer()).write(CxxVector::end((tickets.as_pointer()).bind_lvalue()));
                __tmp_28.as_pointer()
            },
        ) {
            (__tmp_22, __tmp_27) => {
                Cpp17EqualityComparable::is_equal(
                    ((__tmp_22).clone()).bind_lvalue_const(),
                    ((__tmp_27).clone()).bind_lvalue_const(),
                )
            }
        })
    };
    object!(
        badges,
        CxxVector<table28_result_convertible_to_bool_Badge>,
        |badges| {
            let __tmp_29: Value<CxxInitializerList<table28_result_convertible_to_bool_Badge>>;
            Constructor::constructor(
                (badges.clone()),
                (({
                    __tmp_29 = Rc::new(RefCell::new(CxxInitializerList::new([
                        table28_result_convertible_to_bool_Badge { id: 1 },
                        table28_result_convertible_to_bool_Badge { id: 2 },
                        table28_result_convertible_to_bool_Badge { id: 3 },
                    ])));
                    __tmp_29.as_pointer()
                })
                .bind_parameter_object(),),
            )
        }
    );
    {
        let __tmp_31: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_32: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_30: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(
            (Indirection::indirection(
                ({
                    ({
                        let __tmp_33: Value<i32> = Rc::new(RefCell::new(2));
                        {
                            let __it = ({
                                (__tmp_31.as_pointer())
                                    .write(CxxVector::begin((badges.as_pointer()).bind_lvalue()));
                                __tmp_31.as_pointer()
                            })
                            .bind_parameter_object();
                            let __last = ({
                                (__tmp_32.as_pointer())
                                    .write(CxxVector::end((badges.as_pointer()).bind_lvalue()));
                                __tmp_32.as_pointer()
                            })
                            .bind_parameter_object();
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                    .as_pointer()
                                    .bind_lvalue_const(),
                                __tmp_33.as_pointer().clone().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (__tmp_30.as_pointer()),
                                __it.as_pointer().bind_rvalue(),
                            );
                        }
                    });
                    __tmp_30.as_pointer()
                })
                .bind_lvalue_const()
            )
            .as_pointer()
            .with(|__s| __s.id)
                == 2)
        )
    };
    {
        let __tmp_36: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_37: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_35: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_40: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(match (
            {
                ({
                    let __tmp_38: Value<i32> = Rc::new(RefCell::new(8));
                    {
                        let __it = ({
                            (__tmp_36.as_pointer())
                                .write(CxxVector::begin((badges.as_pointer()).bind_lvalue()));
                            __tmp_36.as_pointer()
                        })
                        .bind_parameter_object();
                        let __last = ({
                            (__tmp_37.as_pointer())
                                .write(CxxVector::end((badges.as_pointer()).bind_lvalue()));
                            __tmp_37.as_pointer()
                        })
                        .bind_parameter_object();
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                .as_pointer()
                                .bind_lvalue_const(),
                            __tmp_38.as_pointer().clone().bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        MoveConstructible::move_constructor(
                            (__tmp_35.as_pointer()),
                            __it.as_pointer().bind_rvalue(),
                        );
                    }
                });
                __tmp_35.as_pointer()
            },
            {
                (__tmp_40.as_pointer()).write(CxxVector::end((badges.as_pointer()).bind_lvalue()));
                __tmp_40.as_pointer()
            },
        ) {
            (__tmp_34, __tmp_39) => {
                Cpp17EqualityComparable::is_equal(
                    ((__tmp_34).clone()).bind_lvalue_const(),
                    ((__tmp_39).clone()).bind_lvalue_const(),
                )
            }
        })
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
    pub fn operator_lt(this: Ptr<Self>, other: Ptr<table29_member_operator_Version>) -> bool {
        (*less_calls_2.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.major) } < { other.with(|__s| __s.major) })
            || (({ this.with(|__s| __s.major) } == { other.with(|__s| __s.major) })
                && ({ this.with(|__s| __s.minor) } < { other.with(|__s| __s.minor) }));
    }
}
operators!(
    table29_member_operator_Version,
    is_less = |__lhs, __rhs| {
        ({ table29_member_operator_Version::operator_lt((__lhs).clone(), (__rhs).clone()) })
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
            old_version.as_pointer().clone().bind_lvalue_const(),
            new_version.as_pointer().clone().bind_lvalue_const(),
        ) {
            new_version.as_pointer()
        } else {
            old_version.as_pointer()
        }
        .with(|__s| __s.major)
            == 2)
    );
    assert!(
        (if LessThanComparable::is_less(
            new_version.as_pointer().clone().bind_lvalue_const(),
            old_version.as_pointer().clone().bind_lvalue_const(),
        ) {
            new_version.as_pointer()
        } else {
            old_version.as_pointer()
        }
        .with(|__s| __s.major)
            == 1)
    );
    assert!((less_calls_2.with(|rc| *rc.borrow()) == 2));
    object!(
        versions,
        CxxVector<table29_member_operator_Version>,
        |versions| {
            let __tmp_41: Value<CxxInitializerList<table29_member_operator_Version>>;
            Constructor::constructor(
                (versions.clone()),
                (({
                    __tmp_41 = Rc::new(RefCell::new(CxxInitializerList::new([
                        table29_member_operator_Version { major: 2, minor: 1 },
                        table29_member_operator_Version { major: 1, minor: 9 },
                        table29_member_operator_Version { major: 2, minor: 0 },
                    ])));
                    __tmp_41.as_pointer()
                })
                .bind_parameter_object(),),
            )
        }
    );
    {
        let __tmp_42: Value<RandomAccessIterator<table29_member_operator_Version>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_43: Value<RandomAccessIterator<table29_member_operator_Version>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __first = ({
                (__tmp_42.as_pointer())
                    .write(CxxVector::begin((versions.as_pointer()).bind_lvalue()));
                __tmp_42.as_pointer()
            })
            .bind_parameter_object();
            let __last = ({
                (__tmp_43.as_pointer())
                    .write(CxxVector::end((versions.as_pointer()).bind_lvalue()));
                __tmp_43.as_pointer()
            })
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
        (CxxVector::element((versions.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.major)
            == 1)
            && (CxxVector::element((versions.as_pointer()).bind_lvalue(), 0_usize)
                .with(|__s| __s.minor)
                == 9)
    );
    assert!(
        (CxxVector::element((versions.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.major)
            == 2)
            && (CxxVector::element((versions.as_pointer()).bind_lvalue(), 1_usize)
                .with(|__s| __s.minor)
                == 0)
    );
    assert!(
        (CxxVector::element((versions.as_pointer()).bind_lvalue(), 2_usize).with(|__s| __s.major)
            == 2)
            && (CxxVector::element((versions.as_pointer()).bind_lvalue(), 2_usize)
                .with(|__s| __s.minor)
                == 1)
    );
    {
        let __tmp_45: Value<RandomAccessIterator<table29_member_operator_Version>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_46: Value<RandomAccessIterator<table29_member_operator_Version>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_44: Value<RandomAccessIterator<table29_member_operator_Version>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(
            (Indirection::indirection(
                ({
                    {
                        let __it = ({
                            (__tmp_45.as_pointer())
                                .write(CxxVector::begin((versions.as_pointer()).bind_lvalue()));
                            __tmp_45.as_pointer()
                        })
                        .bind_parameter_object();
                        let __last = ({
                            (__tmp_46.as_pointer())
                                .write(CxxVector::end((versions.as_pointer()).bind_lvalue()));
                            __tmp_46.as_pointer()
                        })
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
                        MoveConstructible::move_constructor(
                            (__tmp_44.as_pointer()),
                            __best.as_pointer().bind_rvalue(),
                        );
                    };
                    __tmp_44.as_pointer()
                })
                .bind_lvalue_const()
            )
            .as_pointer()
            .with(|__s| __s.minor)
                == 1)
        )
    };
    let downloads: Value<
        Map<table29_member_operator_Version, (Value<table29_member_operator_Version>, Value<i32>)>,
    > = Rc::new(RefCell::new(Map::new()));
    match (new_version.as_pointer(),) {
        (__tmp_47,) => ({ (*downloads.borrow_mut()).subscript(__tmp_47, || 0_i32) }),
    }
    .write(7);
    match (old_version.as_pointer(),) {
        (__tmp_48,) => ({ (*downloads.borrow_mut()).subscript(__tmp_48, || 0_i32) }),
    }
    .write(3);
    {
        match (new_version.as_pointer(),) {
            (__tmp_49,) => ({ (*downloads.borrow_mut()).subscript(__tmp_49, || 0_i32) }),
        }
        .with_mut(|__v| *__v = *__v + 1)
    };
    assert!(({ ((*downloads.borrow()).len() == 2_usize) }));
    {
        let __tmp_50: Value<
            BidirectionalIterator<(Value<table29_member_operator_Version>, Value<i32>)>,
        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(
            ((*(*Indirection::indirection(
                ({
                    (__tmp_50.as_pointer()).write(downloads.as_pointer().with(
                        |__m: &Map<
                            table29_member_operator_Version,
                            (Value<table29_member_operator_Version>, Value<i32>),
                        >| __m.begin(),
                    ));
                    __tmp_50.as_pointer()
                })
                .bind_lvalue_const()
            )
            .as_pointer()
            .upgrade()
            .deref())
            .1
            .borrow())
                == 3)
        )
    };
    assert!(
        ((match (new_version.as_pointer(),) {
            (__tmp_51,) => {
                ({ (*downloads.borrow_mut()).subscript(__tmp_51, || 0_i32) })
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
    pub fn operator_lt(this: Ptr<Self>, mut other: table29_other_operator_shapes_Weight) -> bool {
        return (this.with(|__s| __s.grams) < other.grams);
    }
}
operators!(
    table29_other_operator_shapes_Weight,
    is_less = |__lhs, __rhs| {
        ({
            table29_other_operator_shapes_Weight::operator_lt((__lhs).clone(), {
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
    is_less = |__lhs, __rhs| { ({ operator_lt_4((__lhs).clone(), (__rhs).clone(),) }) },
);
pub fn operator_lt_4(
    lhs: Ptr<table29_other_operator_shapes_Height>,
    rhs: Ptr<table29_other_operator_shapes_Height>,
) -> bool {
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
        this: Ptr<Self>,
        other: Ptr<table29_other_operator_shapes_Depth>,
    ) -> libcc2rs::StrongOrdering {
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
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Length {
    #[offset(0)]
    pub meters: i32,
}
impl table29_other_operator_shapes_Length {
    pub fn operator_cmp(
        this: Ptr<Self>,
        _a0: Ptr<table29_other_operator_shapes_Length>,
    ) -> libcc2rs::StrongOrdering {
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
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<table29_other_operator_shapes_Length>) -> bool {
        return ({ this.with(|__s| __s.meters) } == { _a0.with(|__s| __s.meters) });
    }
}
operators!(
    table29_other_operator_shapes_Length,
    is_equal = |__lhs, __rhs| {
        ({ table29_other_operator_shapes_Length::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
    is_not_equal = |__lhs, __rhs| {
        !({ table29_other_operator_shapes_Length::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({ table29_other_operator_shapes_Length::operator_cmp((__lhs).clone(), (__rhs).clone()) })
    },
);
pub fn test_5() {
    assert!(
        ({
            let __tmp_52: Value<table29_other_operator_shapes_Weight> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Weight {
                    grams: 3,
                }));
            let __tmp_53: Value<table29_other_operator_shapes_Weight> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Weight {
                    grams: 5,
                }));
            if LessThanComparable::is_less(
                (__tmp_52.as_pointer()).clone().bind_lvalue_const(),
                (__tmp_53.as_pointer()).clone().bind_lvalue_const(),
            ) {
                (__tmp_53.as_pointer())
            } else {
                (__tmp_52.as_pointer())
            }
            .with(|__s| __s.grams)
        } == 5)
    );
    assert!(
        ({
            let __tmp_54: Value<table29_other_operator_shapes_Height> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Height {
                    millimeters: 50,
                }));
            let __tmp_55: Value<table29_other_operator_shapes_Height> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Height {
                    millimeters: 30,
                }));
            if LessThanComparable::is_less(
                (__tmp_54.as_pointer()).clone().bind_lvalue_const(),
                (__tmp_55.as_pointer()).clone().bind_lvalue_const(),
            ) {
                (__tmp_54.as_pointer())
            } else {
                (__tmp_55.as_pointer())
            }
            .with(|__s| __s.millimeters)
        } == 30)
    );
    assert!(
        ({
            let __tmp_56: Value<table29_other_operator_shapes_Depth> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Depth {
                    millimeters: 7,
                }));
            let __tmp_57: Value<table29_other_operator_shapes_Depth> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Depth {
                    millimeters: 4,
                }));
            if LessThanComparable::is_less(
                (__tmp_56.as_pointer()).clone().bind_lvalue_const(),
                (__tmp_57.as_pointer()).clone().bind_lvalue_const(),
            ) {
                (__tmp_57.as_pointer())
            } else {
                (__tmp_56.as_pointer())
            }
            .with(|__s| __s.millimeters)
        } == 7)
    );
    assert!(
        ({
            let __tmp_58: Value<table29_other_operator_shapes_Length> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Length {
                    meters: 9,
                }));
            let __tmp_59: Value<table29_other_operator_shapes_Length> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Length {
                    meters: 2,
                }));
            if LessThanComparable::is_less(
                (__tmp_58.as_pointer()).clone().bind_lvalue_const(),
                (__tmp_59.as_pointer()).clone().bind_lvalue_const(),
            ) {
                (__tmp_58.as_pointer())
            } else {
                (__tmp_59.as_pointer())
            }
            .with(|__s| __s.meters)
        } == 2)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct table29_result_convertible_to_bool_Truth {
    #[offset(0)]
    pub value: bool,
}
impl table29_result_convertible_to_bool_Truth {
    pub fn to_bool(this: Ptr<Self>) -> bool {
        return this.with(|__s| __s.value);
    }
}
operators!(
    table29_result_convertible_to_bool_Truth,
    is_equal = |__lhs, __rhs| {
        ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } == {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } != {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_less = |__lhs, __rhs| {
        ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } < {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_greater = |__lhs, __rhs| {
        ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } > {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } <= {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({ (({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32) } >= {
            (({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32)
        })
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(({ table29_result_convertible_to_bool_Truth::to_bool((__lhs).clone()) }) as i32),
            &(({ table29_result_convertible_to_bool_Truth::to_bool((__rhs).clone()) }) as i32),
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
        this: Ptr<Self>,
        other: Ptr<table29_result_convertible_to_bool_Priority>,
    ) -> table29_result_convertible_to_bool_Truth {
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
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    },
    is_less = |__lhs, __rhs| {
        ({
            table29_result_convertible_to_bool_Truth::to_bool(
                Rc::new(RefCell::new(
                    ({
                        table29_result_convertible_to_bool_Priority::operator_lt(
                            (__lhs).clone(),
                            (__rhs).clone(),
                        )
                    }),
                ))
                .as_pointer(),
            )
        })
    },
);
pub fn test_6() {
    assert!(
        ({
            let __tmp_60: Value<table29_result_convertible_to_bool_Priority> =
                Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                    level: 2,
                }));
            let __tmp_61: Value<table29_result_convertible_to_bool_Priority> =
                Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                    level: 6,
                }));
            if LessThanComparable::is_less(
                (__tmp_60.as_pointer()).clone().bind_lvalue_const(),
                (__tmp_61.as_pointer()).clone().bind_lvalue_const(),
            ) {
                (__tmp_61.as_pointer())
            } else {
                (__tmp_60.as_pointer())
            }
            .with(|__s| __s.level)
        } == 6)
    );
    assert!(
        ({
            let __tmp_62: Value<table29_result_convertible_to_bool_Priority> =
                Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                    level: 6,
                }));
            let __tmp_63: Value<table29_result_convertible_to_bool_Priority> =
                Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                    level: 2,
                }));
            if LessThanComparable::is_less(
                (__tmp_62.as_pointer()).clone().bind_lvalue_const(),
                (__tmp_63.as_pointer()).clone().bind_lvalue_const(),
            ) {
                (__tmp_62.as_pointer())
            } else {
                (__tmp_63.as_pointer())
            }
            .with(|__s| __s.level)
        } == 2)
    );
    object!(
        priorities,
        CxxVector<table29_result_convertible_to_bool_Priority>,
        |priorities| {
            let __tmp_64: Value<CxxInitializerList<table29_result_convertible_to_bool_Priority>>;
            Constructor::constructor(
                (priorities.clone()),
                (({
                    __tmp_64 = Rc::new(RefCell::new(CxxInitializerList::new([
                        table29_result_convertible_to_bool_Priority { level: 5 },
                        table29_result_convertible_to_bool_Priority { level: 1 },
                        table29_result_convertible_to_bool_Priority { level: 3 },
                    ])));
                    __tmp_64.as_pointer()
                })
                .bind_parameter_object(),),
            )
        }
    );
    {
        let __tmp_65: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_66: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __first = ({
                (__tmp_65.as_pointer())
                    .write(CxxVector::begin((priorities.as_pointer()).bind_lvalue()));
                __tmp_65.as_pointer()
            })
            .bind_parameter_object();
            let __last = ({
                (__tmp_66.as_pointer())
                    .write(CxxVector::end((priorities.as_pointer()).bind_lvalue()));
                __tmp_66.as_pointer()
            })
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
        (CxxVector::element((priorities.as_pointer()).bind_lvalue(), 0_usize)
            .with(|__s| __s.level)
            == 1)
    );
    assert!(
        (CxxVector::element((priorities.as_pointer()).bind_lvalue(), 1_usize)
            .with(|__s| __s.level)
            == 3)
    );
    assert!(
        (CxxVector::element((priorities.as_pointer()).bind_lvalue(), 2_usize)
            .with(|__s| __s.level)
            == 5)
    );
    {
        let __tmp_68: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_69: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_67: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(
            (Indirection::indirection(
                ({
                    {
                        let __it = ({
                            (__tmp_68.as_pointer())
                                .write(CxxVector::begin((priorities.as_pointer()).bind_lvalue()));
                            __tmp_68.as_pointer()
                        })
                        .bind_parameter_object();
                        let __last = ({
                            (__tmp_69.as_pointer())
                                .write(CxxVector::end((priorities.as_pointer()).bind_lvalue()));
                            __tmp_69.as_pointer()
                        })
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
                        MoveConstructible::move_constructor(
                            (__tmp_67.as_pointer()),
                            __best.as_pointer().bind_rvalue(),
                        );
                    };
                    __tmp_67.as_pointer()
                })
                .bind_lvalue_const()
            )
            .as_pointer()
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
        this: Ptr<Self>,
        other: Ptr<pairs_spec_p3_members_order_pairs_Rank>,
    ) -> bool {
        return ({ this.with(|__s| __s.value) } < { other.with(|__s| __s.value) });
    }
}
operators!(
    pairs_spec_p3_members_order_pairs_Rank,
    is_less = |__lhs, __rhs| {
        ({ pairs_spec_p3_members_order_pairs_Rank::operator_lt((__lhs).clone(), (__rhs).clone()) })
    },
);
pub fn test_7() {
    let low: Value<(Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)> =
        Rc::new(RefCell::new((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 1 }),
            )),
            Rc::new(RefCell::new(9)),
        )));
    let high: Value<(Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)> =
        Rc::new(RefCell::new((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 2 }),
            )),
            Rc::new(RefCell::new(0)),
        )));
    let high_later: Value<(Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)> =
        Rc::new(RefCell::new((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 2 }),
            )),
            Rc::new(RefCell::new(5)),
        )));
    assert!(LessThanComparable::is_less(
        (low.as_pointer()).bind_lvalue_const(),
        (high.as_pointer()).bind_lvalue_const()
    ));
    assert!(LessThanComparable::is_less(
        (high.as_pointer()).bind_lvalue_const(),
        (high_later.as_pointer()).bind_lvalue_const()
    ));
    assert!(LessThanComparable::is_less(
        (low.as_pointer()).bind_lvalue_const(),
        (high_later.as_pointer()).bind_lvalue_const()
    ));
    assert!(!LessThanComparable::is_less(
        (high.as_pointer()).bind_lvalue_const(),
        (low.as_pointer()).bind_lvalue_const()
    ));
    assert!(!LessThanComparable::is_less(
        (high_later.as_pointer()).bind_lvalue_const(),
        (high.as_pointer()).bind_lvalue_const()
    ));
    assert!(
        !(LessThanComparable::is_less(
            (high.as_pointer()).bind_lvalue_const(),
            (low.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        ({
            ((*(*if LessThanComparable::is_less(
                low.as_pointer().clone().bind_lvalue_const(),
                high.as_pointer().clone().bind_lvalue_const(),
            ) {
                high.as_pointer()
            } else {
                low.as_pointer()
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
