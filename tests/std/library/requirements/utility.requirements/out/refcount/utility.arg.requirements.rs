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
        (CxxVector<table28_equal_operator_Ticket>),
        |tickets| Constructor::constructor(
            (tickets.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    table28_equal_operator_Ticket { number: 4 },
                    table28_equal_operator_Ticket { number: 4 },
                    table28_equal_operator_Ticket { number: 7 },
                    table28_equal_operator_Ticket { number: 9 },
                    table28_equal_operator_Ticket { number: 9 },
                ]))))
                .decay(),
                5
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_2: Value<table28_equal_operator_Ticket > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Indirection::indirection(
                (temporary!(
                    __tmp_0,
                    match (temporary!(
                        __tmp_2 =
                            Rc::new(RefCell::new(table28_equal_operator_Ticket { number: 7 }))
                    ),)
                    {
                        (__tmp_1,) => {
                            {
                                let __it: Value<
                                    RandomAccessIterator<table28_equal_operator_Ticket>,
                                > = Rc::new(RefCell::new(CxxVector::begin(
                                    (tickets.as_pointer()).bind_lvalue(),
                                )));
                                let __last: Value<
                                    RandomAccessIterator<table28_equal_operator_Ticket>,
                                > = Rc::new(RefCell::new(CxxVector::end(
                                    (tickets.as_pointer()).bind_lvalue(),
                                )));
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    (__tmp_1).clone().clone().bind_lvalue_const(),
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
                .bind_lvalue_const()
            )
            .as_pointer()
            .with(|__s| __s.number)
                == 7)
        )
    };
    {
        temporary!(__tmp_3: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_3,
                match (
                    (Rc::new(RefCell::new(table28_equal_operator_Ticket { number: 5 })))
                        .as_pointer(),
                ) {
                    (__tmp_4,) => {
                        {
                            let __it: Value<RandomAccessIterator<table28_equal_operator_Ticket>> =
                                Rc::new(RefCell::new(CxxVector::begin(
                                    (tickets.as_pointer()).bind_lvalue(),
                                )));
                            let __last: Value<RandomAccessIterator<table28_equal_operator_Ticket>> =
                                Rc::new(RefCell::new(CxxVector::end(
                                    (tickets.as_pointer()).bind_lvalue(),
                                )));
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                    .as_pointer()
                                    .bind_lvalue_const(),
                                (__tmp_4).clone().clone().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (__tmp_3.as_pointer()),
                                __it.as_pointer().bind_rvalue(),
                            );
                        }
                    }
                }
            ))
            .bind_lvalue_const(),
            ((Rc::new(RefCell::new(CxxVector::end(
                (tickets.as_pointer()).bind_lvalue()
            ))))
            .as_pointer())
            .bind_lvalue_const()
        ))
    };
    object!(
        last,
        (RandomAccessIterator<table28_equal_operator_Ticket>),
        |last| {
            let __it: Value<RandomAccessIterator<table28_equal_operator_Ticket>> = Rc::new(
                RefCell::new(CxxVector::begin((tickets.as_pointer()).bind_lvalue())),
            );
            let __last: Value<RandomAccessIterator<table28_equal_operator_Ticket>> = Rc::new(
                RefCell::new(CxxVector::end((tickets.as_pointer()).bind_lvalue())),
            );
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
    assert!(NotEqualComparable::is_not_equal(
        (last.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(CxxVector::end(
            (tickets.as_pointer()).bind_lvalue()
        ))))
        .as_pointer())
        .bind_lvalue_const()
    ));
    PrefixIncrement::prefix_increment((last.as_pointer()).bind_lvalue()).as_pointer();
    assert!(Cpp17EqualityComparable::is_equal(
        (last.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(CxxVector::end(
            (tickets.as_pointer()).bind_lvalue()
        ))))
        .as_pointer())
        .bind_lvalue_const()
    ));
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
        {
            temporary!(__tmp_5: Value<table28_result_convertible_to_bool_Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                table28_result_convertible_to_bool_Truth::to_bool(temporary!(
                    __tmp_5 = Rc::new(RefCell::new(
                        ({
                            table28_result_convertible_to_bool_Ticket::operator_eq(
                                (__lhs).clone(),
                                (__rhs).clone(),
                            )
                        })
                    ))
                ))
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
        {
            temporary!(__tmp_6: Value<table28_result_convertible_to_bool_Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                table28_result_convertible_to_bool_Truth::to_bool(temporary!(
                    __tmp_6 = Rc::new(RefCell::new(
                        ({
                            table28_result_convertible_to_bool_Badge::operator_eq(
                                (__lhs).clone(),
                                (__rhs).clone(),
                            )
                        })
                    ))
                ))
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
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    table28_result_convertible_to_bool_Ticket { number: 4 },
                    table28_result_convertible_to_bool_Ticket { number: 7 },
                    table28_result_convertible_to_bool_Ticket { number: 9 },
                ]))))
                .decay(),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_9: Value<table28_result_convertible_to_bool_Ticket > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Indirection::indirection(
                (temporary!(
                    __tmp_7,
                    match (temporary!(
                        __tmp_9 =
                            Rc::new(RefCell::new(table28_result_convertible_to_bool_Ticket {
                                number: 9,
                            }))
                    ),)
                    {
                        (__tmp_8,) => {
                            {
                                let __it: Value<
                                    RandomAccessIterator<table28_result_convertible_to_bool_Ticket>,
                                > = Rc::new(RefCell::new(CxxVector::begin(
                                    (tickets.as_pointer()).bind_lvalue(),
                                )));
                                let __last: Value<
                                    RandomAccessIterator<table28_result_convertible_to_bool_Ticket>,
                                > = Rc::new(RefCell::new(CxxVector::end(
                                    (tickets.as_pointer()).bind_lvalue(),
                                )));
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    (__tmp_8).clone().clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                MoveConstructible::move_constructor(
                                    (__tmp_7.as_pointer()),
                                    __it.as_pointer().bind_rvalue(),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const()
            )
            .as_pointer()
            .with(|__s| __s.number)
                == 9)
        )
    };
    {
        temporary!(__tmp_10: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_10,
                match (
                    (Rc::new(RefCell::new(table28_result_convertible_to_bool_Ticket {
                        number: 5,
                    })))
                    .as_pointer(),
                ) {
                    (__tmp_11,) => {
                        {
                            let __it: Value<
                                RandomAccessIterator<table28_result_convertible_to_bool_Ticket>,
                            > = Rc::new(RefCell::new(CxxVector::begin(
                                (tickets.as_pointer()).bind_lvalue(),
                            )));
                            let __last: Value<
                                RandomAccessIterator<table28_result_convertible_to_bool_Ticket>,
                            > = Rc::new(RefCell::new(CxxVector::end(
                                (tickets.as_pointer()).bind_lvalue(),
                            )));
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                    .as_pointer()
                                    .bind_lvalue_const(),
                                (__tmp_11).clone().clone().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (__tmp_10.as_pointer()),
                                __it.as_pointer().bind_rvalue(),
                            );
                        }
                    }
                }
            ))
            .bind_lvalue_const(),
            ((Rc::new(RefCell::new(CxxVector::end(
                (tickets.as_pointer()).bind_lvalue()
            ))))
            .as_pointer())
            .bind_lvalue_const()
        ))
    };
    object!(
        badges,
        (CxxVector<table28_result_convertible_to_bool_Badge>),
        |badges| Constructor::constructor(
            (badges.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    table28_result_convertible_to_bool_Badge { id: 1 },
                    table28_result_convertible_to_bool_Badge { id: 2 },
                    table28_result_convertible_to_bool_Badge { id: 3 },
                ]))))
                .decay(),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Indirection::indirection(
                (temporary!(
                    __tmp_12,
                    match (temporary!(__tmp_14 = Rc::new(RefCell::new(2))),) {
                        (__tmp_13,) => {
                            {
                                let __it: Value<
                                    RandomAccessIterator<table28_result_convertible_to_bool_Badge>,
                                > = Rc::new(RefCell::new(CxxVector::begin(
                                    (badges.as_pointer()).bind_lvalue(),
                                )));
                                let __last: Value<
                                    RandomAccessIterator<table28_result_convertible_to_bool_Badge>,
                                > = Rc::new(RefCell::new(CxxVector::end(
                                    (badges.as_pointer()).bind_lvalue(),
                                )));
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    (__tmp_13).clone().clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                MoveConstructible::move_constructor(
                                    (__tmp_12.as_pointer()),
                                    __it.as_pointer().bind_rvalue(),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const()
            )
            .as_pointer()
            .with(|__s| __s.id)
                == 2)
        )
    };
    {
        temporary!(__tmp_15: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_15,
                match ((Rc::new(RefCell::new(8))).as_pointer(),) {
                    (__tmp_16,) => {
                        {
                            let __it: Value<
                                RandomAccessIterator<table28_result_convertible_to_bool_Badge>,
                            > = Rc::new(RefCell::new(CxxVector::begin(
                                (badges.as_pointer()).bind_lvalue(),
                            )));
                            let __last: Value<
                                RandomAccessIterator<table28_result_convertible_to_bool_Badge>,
                            > = Rc::new(RefCell::new(CxxVector::end(
                                (badges.as_pointer()).bind_lvalue(),
                            )));
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                    .as_pointer()
                                    .bind_lvalue_const(),
                                (__tmp_16).clone().clone().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (__tmp_15.as_pointer()),
                                __it.as_pointer().bind_rvalue(),
                            );
                        }
                    }
                }
            ))
            .bind_lvalue_const(),
            ((Rc::new(RefCell::new(CxxVector::end(
                (badges.as_pointer()).bind_lvalue()
            ))))
            .as_pointer())
            .bind_lvalue_const()
        ))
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
        (CxxVector<table29_member_operator_Version>),
        |versions| Constructor::constructor(
            (versions.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    table29_member_operator_Version { major: 2, minor: 1 },
                    table29_member_operator_Version { major: 1, minor: 9 },
                    table29_member_operator_Version { major: 2, minor: 0 },
                ]))))
                .decay(),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        let __first: Value<RandomAccessIterator<table29_member_operator_Version>> = Rc::new(
            RefCell::new(CxxVector::begin((versions.as_pointer()).bind_lvalue())),
        );
        let __last: Value<RandomAccessIterator<table29_member_operator_Version>> = Rc::new(
            RefCell::new(CxxVector::end((versions.as_pointer()).bind_lvalue())),
        );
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
        temporary!(__tmp_17: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Indirection::indirection(
                (temporary!(__tmp_17, {
                    let __it: Value<RandomAccessIterator<table29_member_operator_Version>> =
                        Rc::new(RefCell::new(CxxVector::begin(
                            (versions.as_pointer()).bind_lvalue(),
                        )));
                    let __last: Value<RandomAccessIterator<table29_member_operator_Version>> =
                        Rc::new(RefCell::new(CxxVector::end(
                            (versions.as_pointer()).bind_lvalue(),
                        )));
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
                    MoveConstructible::move_constructor(
                        (__tmp_17.as_pointer()),
                        __best.as_pointer().bind_rvalue(),
                    );
                }))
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
    let _dtor_downloads = std::mem::DropGuard::new(downloads.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
    match (new_version.as_pointer(),) {
        (__tmp_18,) => ({ (*downloads.borrow_mut()).subscript(__tmp_18, || 0_i32) }),
    }
    .write(7);
    match (old_version.as_pointer(),) {
        (__tmp_19,) => ({ (*downloads.borrow_mut()).subscript(__tmp_19, || 0_i32) }),
    }
    .write(3);
    {
        match (new_version.as_pointer(),) {
            (__tmp_20,) => ({ (*downloads.borrow_mut()).subscript(__tmp_20, || 0_i32) }),
        }
        .with_mut(|__v| *__v = *__v + 1)
    };
    assert!(({ ((*downloads.borrow()).len() == 2_usize) }));
    {
        temporary!(__tmp_21: Value<BidirectionalIterator<(Value<table29_member_operator_Version>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((*(*Indirection::indirection(
                (temporary!(
                    __tmp_21 = Rc::new(RefCell::new(downloads.as_pointer().with(
                        |__m: &Map<
                            table29_member_operator_Version,
                            (Value<table29_member_operator_Version>, Value<i32>),
                        >| __m.begin()
                    )))
                ))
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
            (__tmp_22,) => {
                ({ (*downloads.borrow_mut()).subscript(__tmp_22, || 0_i32) })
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
#[is_three_way_comparable]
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
            (__tmp_23, __tmp_24) => {
                if LessThanComparable::is_less(
                    (__tmp_23).clone().clone().bind_lvalue_const(),
                    (__tmp_24).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_24).clone()
                } else {
                    (__tmp_23).clone()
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
            (__tmp_25, __tmp_26) => {
                if LessThanComparable::is_less(
                    (__tmp_26).clone().clone().bind_lvalue_const(),
                    (__tmp_25).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_26).clone()
                } else {
                    (__tmp_25).clone()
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
            (__tmp_27, __tmp_28) => {
                if LessThanComparable::is_less(
                    (__tmp_27).clone().clone().bind_lvalue_const(),
                    (__tmp_28).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_28).clone()
                } else {
                    (__tmp_27).clone()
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
            (__tmp_29, __tmp_30) => {
                if LessThanComparable::is_less(
                    (__tmp_30).clone().clone().bind_lvalue_const(),
                    (__tmp_29).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_30).clone()
                } else {
                    (__tmp_29).clone()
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
        {
            temporary!(__tmp_31: Value<table29_result_convertible_to_bool_Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                table29_result_convertible_to_bool_Truth::to_bool(temporary!(
                    __tmp_31 = Rc::new(RefCell::new(
                        ({
                            table29_result_convertible_to_bool_Priority::operator_lt(
                                (__lhs).clone(),
                                (__rhs).clone(),
                            )
                        })
                    ))
                ))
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
            (__tmp_32, __tmp_33) => {
                if LessThanComparable::is_less(
                    (__tmp_32).clone().clone().bind_lvalue_const(),
                    (__tmp_33).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_33).clone()
                } else {
                    (__tmp_32).clone()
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
            (__tmp_34, __tmp_35) => {
                if LessThanComparable::is_less(
                    (__tmp_35).clone().clone().bind_lvalue_const(),
                    (__tmp_34).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_35).clone()
                } else {
                    (__tmp_34).clone()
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
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    table29_result_convertible_to_bool_Priority { level: 5 },
                    table29_result_convertible_to_bool_Priority { level: 1 },
                    table29_result_convertible_to_bool_Priority { level: 3 },
                ]))))
                .decay(),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    {
        let __first: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority>> =
            Rc::new(RefCell::new(CxxVector::begin(
                (priorities.as_pointer()).bind_lvalue(),
            )));
        let __last: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority>> =
            Rc::new(RefCell::new(CxxVector::end(
                (priorities.as_pointer()).bind_lvalue(),
            )));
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
        temporary!(__tmp_36: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Indirection::indirection(
                (temporary!(__tmp_36, {
                    let __it: Value<
                        RandomAccessIterator<table29_result_convertible_to_bool_Priority>,
                    > = Rc::new(RefCell::new(CxxVector::begin(
                        (priorities.as_pointer()).bind_lvalue(),
                    )));
                    let __last: Value<
                        RandomAccessIterator<table29_result_convertible_to_bool_Priority>,
                    > = Rc::new(RefCell::new(CxxVector::end(
                        (priorities.as_pointer()).bind_lvalue(),
                    )));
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
                    MoveConstructible::move_constructor(
                        (__tmp_36.as_pointer()),
                        __best.as_pointer().bind_rvalue(),
                    );
                }))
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
impl Cpp17EqualityComparable<table28_equal_operator_Ticket> for table28_equal_operator_Ticket {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<bool>,
        a: LvalueRef<Const<table28_equal_operator_Ticket>>,
        b: LvalueRef<Const<table28_equal_operator_Ticket>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ table28_equal_operator_Ticket::operator_eq((a).clone(), (b).clone()) }));
    }
    fn is_equal(
        a: LvalueRef<Const<table28_equal_operator_Ticket>>,
        b: LvalueRef<Const<table28_equal_operator_Ticket>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_37: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_37 = Rc::new(RefCell::new(
                            ({
                                table28_equal_operator_Ticket::operator_eq((a).clone(), (b).clone())
                            })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_37.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl Cpp17EqualityComparable<table28_result_convertible_to_bool_Ticket>
    for table28_result_convertible_to_bool_Ticket
{
    type EqualResult = table28_result_convertible_to_bool_Truth;
    fn equal(
        __return: Ptr<table28_result_convertible_to_bool_Truth>,
        a: LvalueRef<Const<table28_result_convertible_to_bool_Ticket>>,
        b: LvalueRef<Const<table28_result_convertible_to_bool_Ticket>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ table28_result_convertible_to_bool_Ticket::operator_eq((a).clone(), (b).clone()) }),
        );
    }
    fn is_equal(
        a: LvalueRef<Const<table28_result_convertible_to_bool_Ticket>>,
        b: LvalueRef<Const<table28_result_convertible_to_bool_Ticket>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_38: Value<table28_result_convertible_to_bool_Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_38 = Rc::new(RefCell::new(
                            ({
                                table28_result_convertible_to_bool_Ticket::operator_eq(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        ))
                    );
                    <table28_result_convertible_to_bool_Truth as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_38.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl Cpp17EqualityComparable<i32> for table28_result_convertible_to_bool_Badge {
    type EqualResult = table28_result_convertible_to_bool_Truth;
    fn equal(
        __return: Ptr<table28_result_convertible_to_bool_Truth>,
        a: LvalueRef<Const<table28_result_convertible_to_bool_Badge>>,
        b: LvalueRef<Const<i32>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ table28_result_convertible_to_bool_Badge::operator_eq((a).clone(), (b).clone()) }),
        );
    }
    fn is_equal(
        a: LvalueRef<Const<table28_result_convertible_to_bool_Badge>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_39: Value<table28_result_convertible_to_bool_Truth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_39 = Rc::new(RefCell::new(
                            ({
                                table28_result_convertible_to_bool_Badge::operator_eq(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        ))
                    );
                    <table28_result_convertible_to_bool_Truth as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_39.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl ConvertibleTo<bool> for table28_result_convertible_to_bool_Truth {
    fn convert(__return: Ptr<bool>, from: RvalueRef<table28_result_convertible_to_bool_Truth>) {
        let from = from.as_pointer();
        __return.write(({ table28_result_convertible_to_bool_Truth::to_bool((from).clone()) }));
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = less_calls_2.with(|_| ());
}
