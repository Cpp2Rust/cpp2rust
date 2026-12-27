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
#[is_copy_constructible]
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
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ this.with(|__s| __s.number) } == { other.with(|__s| __s.number) });
    }
}
pub fn test_0() {
    object!(
        mut tickets,
        (CxxVector<table28_equal_operator_Ticket>),
        |tickets| CxxVector::construct(
            (tickets),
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
        temporary!(__tmp_1: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<table28_equal_operator_Ticket > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Indirection::indirection(
                (temporary!(
                    __tmp_0,
                    ({
                        temporary!(
                            __tmp_3 =
                                Rc::new(RefCell::new(table28_equal_operator_Ticket { number: 7 }))
                        );
                        {
                            let __it =
                                (temporary!(__tmp_1 = Rc::new(RefCell::new((tickets).begin()))))
                                    .bind_parameter_object();
                            let __last =
                                (temporary!(__tmp_2 = Rc::new(RefCell::new((tickets).end()))))
                                    .bind_parameter_object();
                            let __value = <table28_equal_operator_Ticket>::reference_from(
                                (__tmp_3.as_pointer()).bind_lvalue_const(),
                            );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_0.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }
                    })
                ))
                .bind_lvalue_const()
            )
            .as_pointer()
            .with(|__s| __s.number)
                == 7)
        )
    };
    {
        temporary!(__tmp_5: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<table28_equal_operator_Ticket > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_4,
                    ({
                        temporary!(
                            __tmp_7 =
                                Rc::new(RefCell::new(table28_equal_operator_Ticket { number: 5 }))
                        );
                        {
                            let __it =
                                (temporary!(__tmp_5 = Rc::new(RefCell::new((tickets).begin()))))
                                    .bind_parameter_object();
                            let __last =
                                (temporary!(__tmp_6 = Rc::new(RefCell::new((tickets).end()))))
                                    .bind_parameter_object();
                            let __value = <table28_equal_operator_Ticket>::reference_from(
                                (__tmp_7.as_pointer()).bind_lvalue_const(),
                            );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_4.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }
                    })
                ))
                .bind_lvalue_const(),
                ((Rc::new(RefCell::new((tickets).end()))).as_pointer()).bind_lvalue_const()
            ))
        )
    };
    object!(
        last,
        (RandomAccessIterator<table28_equal_operator_Ticket>),
        |last| {
            temporary!(__tmp_8: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<RandomAccessIterator<table28_equal_operator_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __it = (temporary!(__tmp_8 = Rc::new(RefCell::new((tickets).begin()))))
                    .bind_parameter_object();
                let __last = (temporary!(__tmp_9 = Rc::new(RefCell::new((tickets).end()))))
                    .bind_parameter_object();
                if Cpp17EqualityComparable::is_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    Constructor::construct((last.clone()), (__last.as_pointer().bind_rvalue(),));
                } else {
                    object!(
                        __write,
                        RandomAccessIterator<table28_equal_operator_Ticket>,
                        |__this| Constructor::construct(
                            __this,
                            (__it.as_pointer().bind_lvalue_const(),)
                        )
                    );
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) {
                        if !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__write.as_pointer().bind_lvalue_const()),
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                        ) {
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            <table28_equal_operator_Ticket as AssignableFrom<_>>::assign_from(
                                Indirection::indirection(__write.as_pointer().bind_lvalue_const()),
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                            );
                        }
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                    Constructor::construct((last.clone()), (__write.as_pointer().bind_rvalue(),));
                }
            }
        }
    );
    assert!(
        ((((tickets).element((0_usize)).with(|__s| __s.number) == 4)
            && ((tickets).element((1_usize)).with(|__s| __s.number) == 7))
            && ((tickets).element((2_usize)).with(|__s| __s.number) == 9))
    );
    PrefixIncrement::prefix_increment((last.as_pointer()).bind_lvalue()).as_pointer();
    assert!(
        (NotEqualComparable::is_not_equal(
            (last.as_pointer()).bind_lvalue_const(),
            ((Rc::new(RefCell::new((tickets).end()))).as_pointer()).bind_lvalue_const()
        ))
    );
    PrefixIncrement::prefix_increment((last.as_pointer()).bind_lvalue()).as_pointer();
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (last.as_pointer()).bind_lvalue_const(),
            ((Rc::new(RefCell::new((tickets).end()))).as_pointer()).bind_lvalue_const()
        ))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct table28_result_convertible_to_bool_Truth {
    #[offset(0)]
    pub value: bool,
}
impl table28_result_convertible_to_bool_Truth {
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return this.with(|__s| __s.value);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
        let this = this.const_cast();
        let other = other.const_cast();
        return table28_result_convertible_to_bool_Truth {
            value: ({ this.with(|__s| __s.number) } == { other.with(|__s| __s.number) }),
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
        let this = this.const_cast();
        let other = other.const_cast();
        return table28_result_convertible_to_bool_Truth {
            value: ({ this.with(|__s| __s.id) } == { (other.read()) }),
        };
    }
}
pub fn test_1() {
    object!(
        mut tickets,
        (CxxVector<table28_result_convertible_to_bool_Ticket>),
        |tickets| CxxVector::construct(
            (tickets),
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
        temporary!(__tmp_11: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<table28_result_convertible_to_bool_Ticket > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Indirection::indirection(
                (temporary!(
                    __tmp_10,
                    ({
                        temporary!(
                            __tmp_13 =
                                Rc::new(RefCell::new(table28_result_convertible_to_bool_Ticket {
                                    number: 9,
                                }))
                        );
                        {
                            let __it =
                                (temporary!(__tmp_11 = Rc::new(RefCell::new((tickets).begin()))))
                                    .bind_parameter_object();
                            let __last =
                                (temporary!(__tmp_12 = Rc::new(RefCell::new((tickets).end()))))
                                    .bind_parameter_object();
                            let __value =
                                <table28_result_convertible_to_bool_Ticket>::reference_from(
                                    (__tmp_13.as_pointer()).bind_lvalue_const(),
                                );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_10.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }
                    })
                ))
                .bind_lvalue_const()
            )
            .as_pointer()
            .with(|__s| __s.number)
                == 9)
        )
    };
    {
        temporary!(__tmp_15: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<table28_result_convertible_to_bool_Ticket > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<table28_result_convertible_to_bool_Ticket> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_14,
                    ({
                        temporary!(
                            __tmp_17 =
                                Rc::new(RefCell::new(table28_result_convertible_to_bool_Ticket {
                                    number: 5,
                                }))
                        );
                        {
                            let __it =
                                (temporary!(__tmp_15 = Rc::new(RefCell::new((tickets).begin()))))
                                    .bind_parameter_object();
                            let __last =
                                (temporary!(__tmp_16 = Rc::new(RefCell::new((tickets).end()))))
                                    .bind_parameter_object();
                            let __value =
                                <table28_result_convertible_to_bool_Ticket>::reference_from(
                                    (__tmp_17.as_pointer()).bind_lvalue_const(),
                                );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_14.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }
                    })
                ))
                .bind_lvalue_const(),
                ((Rc::new(RefCell::new((tickets).end()))).as_pointer()).bind_lvalue_const()
            ))
        )
    };
    object!(
        mut badges,
        (CxxVector<table28_result_convertible_to_bool_Badge>),
        |badges| CxxVector::construct(
            (badges),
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
        temporary!(__tmp_19: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Indirection::indirection(
                (temporary!(__tmp_18, {
                    let __it = (temporary!(__tmp_19 = Rc::new(RefCell::new((badges).begin()))))
                        .bind_parameter_object();
                    let __last = (temporary!(__tmp_20 = Rc::new(RefCell::new((badges).end()))))
                        .bind_parameter_object();
                    let __value = <i32>::reference_from((2));
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                        __value.clone(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    Constructor::construct(
                        (__tmp_18.as_pointer()),
                        (__it.as_pointer().bind_rvalue(),),
                    );
                }))
                .bind_lvalue_const()
            )
            .as_pointer()
            .with(|__s| __s.id)
                == 2)
        )
    };
    {
        temporary!(__tmp_22: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<table28_result_convertible_to_bool_Badge> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_21, {
                    let __it = (temporary!(__tmp_22 = Rc::new(RefCell::new((badges).begin()))))
                        .bind_parameter_object();
                    let __last = (temporary!(__tmp_23 = Rc::new(RefCell::new((badges).end()))))
                        .bind_parameter_object();
                    let __value = <i32>::reference_from((8));
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                        __value.clone(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    Constructor::construct(
                        (__tmp_21.as_pointer()),
                        (__it.as_pointer().bind_rvalue(),),
                    );
                }))
                .bind_lvalue_const(),
                ((Rc::new(RefCell::new((badges).end()))).as_pointer()).bind_lvalue_const()
            ))
        )
    };
}
thread_local!(
    pub static less_calls_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
        let this = this.const_cast();
        let other = other.const_cast();
        (*less_calls_2.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.major) } < { other.with(|__s| __s.major) })
            || (({ this.with(|__s| __s.major) } == { other.with(|__s| __s.major) })
                && ({ this.with(|__s| __s.minor) } < { other.with(|__s| __s.minor) }));
    }
}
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
        ((libcc2rs::max(
            (old_version.as_pointer()).bind_lvalue_const(),
            (new_version.as_pointer()).bind_lvalue_const()
        ))
        .const_cast()
        .with(|__s| __s.major)
            == 2)
    );
    assert!(
        ((libcc2rs::min(
            (old_version.as_pointer()).bind_lvalue_const(),
            (new_version.as_pointer()).bind_lvalue_const()
        ))
        .const_cast()
        .with(|__s| __s.major)
            == 1)
    );
    assert!((less_calls_2.with(|rc| *rc.borrow()) == 2));
    object!(
        mut versions,
        (CxxVector<table29_member_operator_Version>),
        |versions| CxxVector::construct(
            (versions),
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
        temporary!(__tmp_24: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_24 = Rc::new(RefCell::new((versions).begin()))))
                .bind_parameter_object();
            let __last = (temporary!(__tmp_25 = Rc::new(RefCell::new((versions).end()))))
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
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    assert!(
        (((versions).element((0_usize)).with(|__s| __s.major) == 1)
            && ((versions).element((0_usize)).with(|__s| __s.minor) == 9))
    );
    assert!(
        (((versions).element((1_usize)).with(|__s| __s.major) == 2)
            && ((versions).element((1_usize)).with(|__s| __s.minor) == 0))
    );
    assert!(
        (((versions).element((2_usize)).with(|__s| __s.major) == 2)
            && ((versions).element((2_usize)).with(|__s| __s.minor) == 1))
    );
    {
        temporary!(__tmp_27: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<RandomAccessIterator<table29_member_operator_Version> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Indirection::indirection(
                (temporary!(__tmp_26, {
                    let __it = (temporary!(__tmp_27 = Rc::new(RefCell::new((versions).begin()))))
                        .bind_parameter_object();
                    let __last = (temporary!(__tmp_28 = Rc::new(RefCell::new((versions).end()))))
                        .bind_parameter_object();
                    object!(
                        __best,
                        RandomAccessIterator<table29_member_operator_Version>,
                        |__this| Constructor::construct(
                            __this,
                            (__it.as_pointer().bind_lvalue_const(),)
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
                                Indirection::indirection(__best.as_pointer().bind_lvalue_const()),
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                            ) {
                                CopyAssignable::copy_assign(
                                    __best.as_pointer().bind_lvalue(),
                                    __it.as_pointer().bind_lvalue_const(),
                                );
                            }
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                    }
                    Constructor::construct(
                        (__tmp_26.as_pointer()),
                        (__best.as_pointer().bind_rvalue(),),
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
    let _dtor_downloads = DestroyGuard::new(&downloads);
    match (new_version.as_pointer(),) {
        (__tmp_29,) => {
            ({ (*downloads.borrow_mut()).subscript((__tmp_29).bind_lvalue_const(), || 0_i32) })
        }
    }
    .write(7);
    match (old_version.as_pointer(),) {
        (__tmp_30,) => {
            ({ (*downloads.borrow_mut()).subscript((__tmp_30).bind_lvalue_const(), || 0_i32) })
        }
    }
    .write(3);
    {
        match (new_version.as_pointer(),) {
            (__tmp_31,) => {
                ({ (*downloads.borrow_mut()).subscript((__tmp_31).bind_lvalue_const(), || 0_i32) })
            }
        }
        .with_mut(|__v| *__v = *__v + 1)
    };
    assert!(({ ((*downloads.borrow()).len() == 2_usize) }));
    {
        temporary!(__tmp_32: Value<BidirectionalIterator<(Value<table29_member_operator_Version>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((*(*Indirection::indirection(
                (temporary!(
                    __tmp_32 = Rc::new(RefCell::new(Map::begin((downloads.as_pointer()))))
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
            (__tmp_33,) => {
                ({ (*downloads.borrow_mut()).subscript((__tmp_33).bind_lvalue_const(), || 0_i32) })
            }
        }
        .read())
            == 8)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
        let this = this.const_cast();
        return (this.with(|__s| __s.grams) < other.grams);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Height {
    #[offset(0)]
    pub millimeters: i32,
}
pub fn operator_lt_4(
    lhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
    rhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
) -> bool {
    let lhs = lhs.const_cast();
    let rhs = rhs.const_cast();
    return ({ lhs.with(|__s| __s.millimeters) } < { rhs.with(|__s| __s.millimeters) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
        let this = this.const_cast();
        let other = other.const_cast();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.millimeters)),
            &(other.with(|__s| __s.millimeters)),
        ));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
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
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({ this.with(|__s| __s.meters) } == { _a0.with(|__s| __s.meters) });
    }
}
pub fn test_5() {
    {
        temporary!(__tmp_34: Value<table29_other_operator_shapes_Weight > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<table29_other_operator_shapes_Weight > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((libcc2rs::max(
                (temporary!(
                    __tmp_34 = Rc::new(RefCell::new(table29_other_operator_shapes_Weight {
                        grams: 3,
                    }))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_35 = Rc::new(RefCell::new(table29_other_operator_shapes_Weight {
                        grams: 5,
                    }))
                ))
                .bind_lvalue_const()
            ))
            .const_cast()
            .with(|__s| __s.grams)
                == 5)
        )
    };
    {
        temporary!(__tmp_36: Value<table29_other_operator_shapes_Height > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<table29_other_operator_shapes_Height > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((libcc2rs::min(
                (temporary!(
                    __tmp_36 = Rc::new(RefCell::new(table29_other_operator_shapes_Height {
                        millimeters: 30,
                    }))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_37 = Rc::new(RefCell::new(table29_other_operator_shapes_Height {
                        millimeters: 50,
                    }))
                ))
                .bind_lvalue_const()
            ))
            .const_cast()
            .with(|__s| __s.millimeters)
                == 30)
        )
    };
    {
        temporary!(__tmp_38: Value<table29_other_operator_shapes_Depth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<table29_other_operator_shapes_Depth > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((libcc2rs::max(
                (temporary!(
                    __tmp_38 = Rc::new(RefCell::new(table29_other_operator_shapes_Depth {
                        millimeters: 7,
                    }))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_39 = Rc::new(RefCell::new(table29_other_operator_shapes_Depth {
                        millimeters: 4,
                    }))
                ))
                .bind_lvalue_const()
            ))
            .const_cast()
            .with(|__s| __s.millimeters)
                == 7)
        )
    };
    {
        temporary!(__tmp_40: Value<table29_other_operator_shapes_Length > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<table29_other_operator_shapes_Length > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((libcc2rs::min(
                (temporary!(
                    __tmp_40 = Rc::new(RefCell::new(table29_other_operator_shapes_Length {
                        meters: 2,
                    }))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_41 = Rc::new(RefCell::new(table29_other_operator_shapes_Length {
                        meters: 9,
                    }))
                ))
                .bind_lvalue_const()
            ))
            .const_cast()
            .with(|__s| __s.meters)
                == 2)
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct table29_result_convertible_to_bool_Truth {
    #[offset(0)]
    pub value: bool,
}
impl table29_result_convertible_to_bool_Truth {
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return this.with(|__s| __s.value);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
        let this = this.const_cast();
        let other = other.const_cast();
        return table29_result_convertible_to_bool_Truth {
            value: ({ this.with(|__s| __s.level) } < { other.with(|__s| __s.level) }),
        };
    }
}
pub fn test_6() {
    {
        temporary!(__tmp_42: Value<table29_result_convertible_to_bool_Priority > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<table29_result_convertible_to_bool_Priority > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((libcc2rs::max(
                (temporary!(
                    __tmp_42 = Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                        level: 2,
                    }))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_43 = Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                        level: 6,
                    }))
                ))
                .bind_lvalue_const()
            ))
            .const_cast()
            .with(|__s| __s.level)
                == 6)
        )
    };
    {
        temporary!(__tmp_44: Value<table29_result_convertible_to_bool_Priority > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<table29_result_convertible_to_bool_Priority > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((libcc2rs::min(
                (temporary!(
                    __tmp_44 = Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                        level: 2,
                    }))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_45 = Rc::new(RefCell::new(table29_result_convertible_to_bool_Priority {
                        level: 6,
                    }))
                ))
                .bind_lvalue_const()
            ))
            .const_cast()
            .with(|__s| __s.level)
                == 2)
        )
    };
    object!(
        mut priorities,
        (CxxVector<table29_result_convertible_to_bool_Priority>),
        |priorities| CxxVector::construct(
            (priorities),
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
        temporary!(__tmp_46: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_46 = Rc::new(RefCell::new((priorities).begin()))))
                .bind_parameter_object();
            let __last = (temporary!(__tmp_47 = Rc::new(RefCell::new((priorities).end()))))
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
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    assert!(((priorities).element((0_usize)).with(|__s| __s.level) == 1));
    assert!(((priorities).element((1_usize)).with(|__s| __s.level) == 3));
    assert!(((priorities).element((2_usize)).with(|__s| __s.level) == 5));
    {
        temporary!(__tmp_49: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<RandomAccessIterator<table29_result_convertible_to_bool_Priority> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Indirection::indirection(
                (temporary!(__tmp_48, {
                    let __it = (temporary!(__tmp_49 = Rc::new(RefCell::new((priorities).begin()))))
                        .bind_parameter_object();
                    let __last = (temporary!(__tmp_50 = Rc::new(RefCell::new((priorities).end()))))
                        .bind_parameter_object();
                    object!(
                        __best,
                        RandomAccessIterator<table29_result_convertible_to_bool_Priority>,
                        |__this| Constructor::construct(
                            __this,
                            (__it.as_pointer().bind_lvalue_const(),)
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
                                Indirection::indirection(__best.as_pointer().bind_lvalue_const()),
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                            ) {
                                CopyAssignable::copy_assign(
                                    __best.as_pointer().bind_lvalue(),
                                    __it.as_pointer().bind_lvalue_const(),
                                );
                            }
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                    }
                    Constructor::construct(
                        (__tmp_48.as_pointer()),
                        (__best.as_pointer().bind_rvalue(),),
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
#[is_copy_constructible]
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
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ this.with(|__s| __s.value) } < { other.with(|__s| __s.value) });
    }
}
pub fn test_7() {
    let low: Value<(Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)> =
        Rc::new(RefCell::new((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 1 }),
            )),
            Rc::new(RefCell::new((9))),
        )));
    let high: Value<(Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)> =
        Rc::new(RefCell::new((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 2 }),
            )),
            Rc::new(RefCell::new((0))),
        )));
    let high_later: Value<(Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)> =
        Rc::new(RefCell::new((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 2 }),
            )),
            Rc::new(RefCell::new((5))),
        )));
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
            ((*(*(libcc2rs::max(
                (low.as_pointer()).bind_lvalue_const(),
                (high.as_pointer()).bind_lvalue_const(),
            ))
            .const_cast()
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
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for table28_equal_operator_Ticket
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.const_cast();
        __return.write(
            ({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for table28_equal_operator_Ticket
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl AssignableFrom<LvalueRef<Self>> for table28_equal_operator_Ticket {
    fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = lhs.as_pointer();
        let rhs = rhs.as_pointer();
        LvalueRef::bind(
            ({
                lhs.write(rhs.read());
                lhs
            })
            .clone(),
        )
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for table28_result_convertible_to_bool_Ticket
{
    type EqualResult = table28_result_convertible_to_bool_Truth;
    fn equal(
        __return: Ptr<table28_result_convertible_to_bool_Truth>,
        a: LvalueRef<Self>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = a.as_pointer();
        let b = b.const_cast();
        __return.write(
            ({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Cpp17EqualityComparable<i32, LvalueRef<Self>, LvalueRef<Const<i32>>>
    for table28_result_convertible_to_bool_Badge
{
    type EqualResult = table28_result_convertible_to_bool_Truth;
    fn equal(
        __return: Ptr<table28_result_convertible_to_bool_Truth>,
        a: LvalueRef<Self>,
        b: LvalueRef<Const<i32>>,
    ) {
        let a = a.as_pointer();
        let b = b.const_cast();
        __return.write(
            ({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_member_operator_Version
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for table29_member_operator_Version
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_other_operator_shapes_Weight
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(({ Self::operator_lt(LvalueRef::bind((a).clone()), b.read()) }));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_other_operator_shapes_Height
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write(({ operator_lt_4(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_other_operator_shapes_Depth
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lt(
            ({ Self::operator_cmp(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_other_operator_shapes_Length
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lt(
            ({ Self::operator_cmp(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_result_convertible_to_bool_Priority
{
    type Result = table29_result_convertible_to_bool_Truth;
    fn less(
        __return: Ptr<table29_result_convertible_to_bool_Truth>,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for table29_result_convertible_to_bool_Priority
{
    type Result = table29_result_convertible_to_bool_Truth;
    fn less(
        __return: Ptr<table29_result_convertible_to_bool_Truth>,
        a: LvalueRef<Self>,
        b: LvalueRef<Self>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for pairs_spec_p3_members_order_pairs_Rank
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl ConvertibleTo<bool> for table28_result_convertible_to_bool_Truth {
    fn convert(__return: Ptr<bool>, from: RvalueRef<Self>) {
        let from = from.as_pointer();
        __return.write(({ Self::to_bool(LvalueRef::bind((from).clone())) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table29_member_operator_Version {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl ConvertibleTo<bool> for table29_result_convertible_to_bool_Truth {
    fn convert(__return: Ptr<bool>, from: RvalueRef<Self>) {
        let from = from.as_pointer();
        __return.write(({ Self::to_bool(LvalueRef::bind((from).clone())) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table28_equal_operator_Ticket {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table28_result_convertible_to_bool_Ticket {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table28_result_convertible_to_bool_Badge {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for table29_member_operator_Version {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table29_result_convertible_to_bool_Priority {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for table28_equal_operator_Ticket {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for table28_result_convertible_to_bool_Ticket {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for table28_result_convertible_to_bool_Badge {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for table29_result_convertible_to_bool_Priority {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = less_calls_2.with(|_| ());
}
