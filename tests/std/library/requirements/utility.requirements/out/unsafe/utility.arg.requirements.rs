#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table28_equal_operator_Ticket {
    pub number: i32,
}
impl table28_equal_operator_Ticket {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table28_equal_operator_Ticket>>,
    ) -> bool {
        let this = (this.as_ptr() as *const table28_equal_operator_Ticket);
        let other = (other.as_ptr() as *const table28_equal_operator_Ticket);
        return (((*this).number) == ((*other).number));
    }
}
pub unsafe fn test_0() {
    object!(
        tickets,
        (CxxVector<table28_equal_operator_Ticket>),
        |tickets| Constructor::construct(
            (tickets),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    table28_equal_operator_Ticket { number: 4 },
                    table28_equal_operator_Ticket { number: 4 },
                    table28_equal_operator_Ticket { number: 7 },
                    table28_equal_operator_Ticket { number: 9 },
                    table28_equal_operator_Ticket { number: 9 },
                ]) as *const table28_equal_operator_Ticket),
                5
            )))
                .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_2: table28_equal_operator_Ticket = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
        assert!(
            (((*Indirection::indirection(
                (temporary!(
                    __tmp_0,
                    match (
                        (temporary!(__tmp_2 = table28_equal_operator_Ticket { number: 7 })
                            as *const table28_equal_operator_Ticket),
                    ) {
                        (__tmp_1,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_3,
                                    (&raw mut __tmp_3)
                                        .write(CxxVector::begin((&mut tickets).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(
                                    __tmp_4,
                                    (&raw mut __tmp_4)
                                        .write(CxxVector::end((&mut tickets).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_1)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_0), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const()
            )
            .as_ptr())
            .number)
                == (7))
        )
    };
    {
        temporary!(__tmp_7: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_5,
                    match ((&mut (table28_equal_operator_Ticket { number: 5 })
                        as *const table28_equal_operator_Ticket),)
                    {
                        (__tmp_6,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_7,
                                    (&raw mut __tmp_7)
                                        .write(CxxVector::begin((&mut tickets).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(
                                    __tmp_8,
                                    (&raw mut __tmp_8)
                                        .write(CxxVector::end((&mut tickets).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_6)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_5), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_9,
                    (&raw mut __tmp_9).write(CxxVector::end((&mut tickets).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    object!(
        last,
        (RandomAccessIterator<table28_equal_operator_Ticket>),
        |last| {
            temporary!(__tmp_10: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
            temporary!(__tmp_11: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
            {
                let __it = (temporary!(
                    __tmp_10,
                    (&raw mut __tmp_10).write(CxxVector::begin((&mut tickets).bind_lvalue()))
                ))
                .bind_parameter_object()
                .as_ptr();
                let __last = (temporary!(
                    __tmp_11,
                    (&raw mut __tmp_11).write(CxxVector::end((&mut tickets).bind_lvalue()))
                ))
                .bind_parameter_object()
                .as_ptr();
                if Cpp17EqualityComparable::is_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    Constructor::construct((last), (__last.bind_rvalue(),));
                } else {
                    Constructor::construct((last), (__it.bind_lvalue_const(),));
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) {
                        if !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection((last).bind_lvalue_const()),
                            Indirection::indirection(__it.bind_lvalue_const()),
                        ) {
                            PrefixIncrement::prefix_increment((last).bind_lvalue());
                            <table28_equal_operator_Ticket as AssignableFrom<_>>::assign_from(
                                Indirection::indirection((last).bind_lvalue_const()),
                                Indirection::indirection(__it.bind_lvalue_const()),
                            );
                        }
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    }
                    PrefixIncrement::prefix_increment((last).bind_lvalue());
                }
            }
        }
    );
    assert!(
        (((((*((CxxVector::element((&mut tickets).bind_lvalue(), (0_usize))).as_ptr()
            as *mut table28_equal_operator_Ticket))
            .number)
            == (4))
            && (((*((CxxVector::element((&mut tickets).bind_lvalue(), (1_usize))).as_ptr()
                as *mut table28_equal_operator_Ticket))
                .number)
                == (7)))
            && (((*((CxxVector::element((&mut tickets).bind_lvalue(), (2_usize))).as_ptr()
                as *mut table28_equal_operator_Ticket))
                .number)
                == (9)))
    );
    PrefixIncrement::prefix_increment((&mut last).bind_lvalue());
    {
        temporary!(__tmp_12: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
        assert!(
            (NotEqualComparable::is_not_equal(
                (&mut last).bind_lvalue_const(),
                (temporary!(
                    __tmp_12,
                    (&raw mut __tmp_12).write(CxxVector::end((&mut tickets).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    PrefixIncrement::prefix_increment((&mut last).bind_lvalue());
    {
        temporary!(__tmp_13: RandomAccessIterator<table28_equal_operator_Ticket> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (&mut last).bind_lvalue_const(),
                (temporary!(
                    __tmp_13,
                    (&raw mut __tmp_13).write(CxxVector::end((&mut tickets).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table28_result_convertible_to_bool_Truth {
    pub value: bool,
}
impl table28_result_convertible_to_bool_Truth {
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const table28_result_convertible_to_bool_Truth);
        return (*this).value;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table28_result_convertible_to_bool_Ticket {
    pub number: i32,
}
impl table28_result_convertible_to_bool_Ticket {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table28_result_convertible_to_bool_Ticket>>,
    ) -> table28_result_convertible_to_bool_Truth {
        let this = (this.as_ptr() as *const table28_result_convertible_to_bool_Ticket);
        let other = (other.as_ptr() as *const table28_result_convertible_to_bool_Ticket);
        return table28_result_convertible_to_bool_Truth {
            value: (((*this).number) == ((*other).number)),
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table28_result_convertible_to_bool_Badge {
    pub id: i32,
}
impl table28_result_convertible_to_bool_Badge {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<i32>>,
    ) -> table28_result_convertible_to_bool_Truth {
        let this = (this.as_ptr() as *const table28_result_convertible_to_bool_Badge);
        let other = (other.as_ptr() as *const i32);
        return table28_result_convertible_to_bool_Truth {
            value: (((*this).id) == (*other)),
        };
    }
}
pub unsafe fn test_1() {
    object!(
        tickets,
        (CxxVector<table28_result_convertible_to_bool_Ticket>),
        |tickets| Constructor::construct(
            (tickets),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    table28_result_convertible_to_bool_Ticket { number: 4 },
                    table28_result_convertible_to_bool_Ticket { number: 7 },
                    table28_result_convertible_to_bool_Ticket { number: 9 },
                ]) as *const table28_result_convertible_to_bool_Ticket),
                3
            )))
                .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_16: table28_result_convertible_to_bool_Ticket = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<table28_result_convertible_to_bool_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<table28_result_convertible_to_bool_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<table28_result_convertible_to_bool_Ticket> = ZeroInitialization::zero_init());
        assert!(
            (((*Indirection::indirection(
                (temporary!(
                    __tmp_14,
                    match ((temporary!(
                        __tmp_16 = table28_result_convertible_to_bool_Ticket { number: 9 }
                    )
                        as *const table28_result_convertible_to_bool_Ticket),)
                    {
                        (__tmp_15,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_17,
                                    (&raw mut __tmp_17)
                                        .write(CxxVector::begin((&mut tickets).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(
                                    __tmp_18,
                                    (&raw mut __tmp_18)
                                        .write(CxxVector::end((&mut tickets).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_15)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_14), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const()
            )
            .as_ptr())
            .number)
                == (9))
        )
    };
    {
        temporary!(__tmp_21: RandomAccessIterator<table28_result_convertible_to_bool_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<table28_result_convertible_to_bool_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: RandomAccessIterator<table28_result_convertible_to_bool_Ticket> = ZeroInitialization::zero_init());
        temporary!(__tmp_23: RandomAccessIterator<table28_result_convertible_to_bool_Ticket> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_19,
                    match (
                        (&mut (table28_result_convertible_to_bool_Ticket { number: 5 })
                            as *const table28_result_convertible_to_bool_Ticket),
                    ) {
                        (__tmp_20,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_21,
                                    (&raw mut __tmp_21)
                                        .write(CxxVector::begin((&mut tickets).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(
                                    __tmp_22,
                                    (&raw mut __tmp_22)
                                        .write(CxxVector::end((&mut tickets).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_20)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_19), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_23,
                    (&raw mut __tmp_23).write(CxxVector::end((&mut tickets).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    object!(
        badges,
        (CxxVector<table28_result_convertible_to_bool_Badge>),
        |badges| Constructor::construct(
            (badges),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    table28_result_convertible_to_bool_Badge { id: 1 },
                    table28_result_convertible_to_bool_Badge { id: 2 },
                    table28_result_convertible_to_bool_Badge { id: 3 },
                ]) as *const table28_result_convertible_to_bool_Badge),
                3
            )))
                .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_26: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_27: RandomAccessIterator<table28_result_convertible_to_bool_Badge> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: RandomAccessIterator<table28_result_convertible_to_bool_Badge> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: RandomAccessIterator<table28_result_convertible_to_bool_Badge> = ZeroInitialization::zero_init());
        assert!(
            (((*Indirection::indirection(
                (temporary!(
                    __tmp_24,
                    match ((temporary!(__tmp_26 = 2) as *const i32),) {
                        (__tmp_25,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_27,
                                    (&raw mut __tmp_27)
                                        .write(CxxVector::begin((&mut badges).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(
                                    __tmp_28,
                                    (&raw mut __tmp_28)
                                        .write(CxxVector::end((&mut badges).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_25)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_24), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const()
            )
            .as_ptr())
            .id) == (2))
        )
    };
    {
        temporary!(__tmp_31: RandomAccessIterator<table28_result_convertible_to_bool_Badge> = ZeroInitialization::zero_init());
        temporary!(__tmp_32: RandomAccessIterator<table28_result_convertible_to_bool_Badge> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: RandomAccessIterator<table28_result_convertible_to_bool_Badge> = ZeroInitialization::zero_init());
        temporary!(__tmp_33: RandomAccessIterator<table28_result_convertible_to_bool_Badge> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_29,
                    match ((&mut (8) as *const i32),) {
                        (__tmp_30,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_31,
                                    (&raw mut __tmp_31)
                                        .write(CxxVector::begin((&mut badges).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(
                                    __tmp_32,
                                    (&raw mut __tmp_32)
                                        .write(CxxVector::end((&mut badges).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_30)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_29), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_33,
                    (&raw mut __tmp_33).write(CxxVector::end((&mut badges).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
}
pub static mut less_calls_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_member_operator_Version {
    pub major: i32,
    pub minor: i32,
}
impl table29_member_operator_Version {
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table29_member_operator_Version>>,
    ) -> bool {
        let this = (this.as_ptr() as *const table29_member_operator_Version);
        let other = (other.as_ptr() as *const table29_member_operator_Version);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_2)).prefix_inc();
        return (((*this).major) < ((*other).major))
            || ((((*this).major) == ((*other).major)) && (((*this).minor) < ((*other).minor)));
    }
}
pub unsafe fn test_3() {
    let mut old_version: table29_member_operator_Version =
        table29_member_operator_Version { major: 1, minor: 4 };
    let mut new_version: table29_member_operator_Version =
        table29_member_operator_Version { major: 2, minor: 0 };
    assert!(
        (((*(({
            let __a: *const _ = (&mut old_version);
            let __b: *const _ = (&mut new_version);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_ptr() as *const table29_member_operator_Version))
            .major)
            == (2))
    );
    assert!(
        (((*(({
            let __a: *const _ = (&mut old_version);
            let __b: *const _ = (&mut new_version);
            if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_ptr() as *const table29_member_operator_Version))
            .major)
            == (1))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_2)) == (2)));
    object!(
        versions,
        (CxxVector<table29_member_operator_Version>),
        |versions| Constructor::construct(
            (versions),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    table29_member_operator_Version { major: 2, minor: 1 },
                    table29_member_operator_Version { major: 1, minor: 9 },
                    table29_member_operator_Version { major: 2, minor: 0 },
                ]) as *const table29_member_operator_Version),
                3
            )))
                .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_34: RandomAccessIterator<table29_member_operator_Version> = ZeroInitialization::zero_init());
        temporary!(__tmp_35: RandomAccessIterator<table29_member_operator_Version> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_34,
                (&raw mut __tmp_34).write(CxxVector::begin((&mut versions).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_35,
                (&raw mut __tmp_35).write(CxxVector::end((&mut versions).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut table29_member_operator_Version {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const table29_member_operator_Version;
                let __b = __at(__y) as *const table29_member_operator_Version;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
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
    };
    assert!(
        ((((*((CxxVector::element((&mut versions).bind_lvalue(), (0_usize))).as_ptr()
            as *mut table29_member_operator_Version))
            .major)
            == (1))
            && (((*((CxxVector::element((&mut versions).bind_lvalue(), (0_usize))).as_ptr()
                as *mut table29_member_operator_Version))
                .minor)
                == (9)))
    );
    assert!(
        ((((*((CxxVector::element((&mut versions).bind_lvalue(), (1_usize))).as_ptr()
            as *mut table29_member_operator_Version))
            .major)
            == (2))
            && (((*((CxxVector::element((&mut versions).bind_lvalue(), (1_usize))).as_ptr()
                as *mut table29_member_operator_Version))
                .minor)
                == (0)))
    );
    assert!(
        ((((*((CxxVector::element((&mut versions).bind_lvalue(), (2_usize))).as_ptr()
            as *mut table29_member_operator_Version))
            .major)
            == (2))
            && (((*((CxxVector::element((&mut versions).bind_lvalue(), (2_usize))).as_ptr()
                as *mut table29_member_operator_Version))
                .minor)
                == (1)))
    );
    {
        temporary!(__tmp_37: RandomAccessIterator<table29_member_operator_Version> = ZeroInitialization::zero_init());
        temporary!(__tmp_38: RandomAccessIterator<table29_member_operator_Version> = ZeroInitialization::zero_init());
        temporary!(__tmp_36: RandomAccessIterator<table29_member_operator_Version> = ZeroInitialization::zero_init());
        assert!(
            (((*Indirection::indirection(
                (temporary!(__tmp_36, {
                    let __it = (temporary!(
                        __tmp_37,
                        (&raw mut __tmp_37).write(CxxVector::begin((&mut versions).bind_lvalue()))
                    ))
                    .bind_parameter_object()
                    .as_ptr();
                    let __last = (temporary!(
                        __tmp_38,
                        (&raw mut __tmp_38).write(CxxVector::end((&mut versions).bind_lvalue()))
                    ))
                    .bind_parameter_object()
                    .as_ptr();
                    Constructor::construct((&raw mut __tmp_36), (__it.bind_lvalue_const(),));
                    if NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            if LessThanComparable::is_less(
                                Indirection::indirection((&raw mut __tmp_36).bind_lvalue_const()),
                                Indirection::indirection(__it.bind_lvalue_const()),
                            ) {
                                CopyAssignable::copy_assign(
                                    (&raw mut __tmp_36).bind_lvalue(),
                                    __it.bind_lvalue_const(),
                                );
                            }
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                    }
                }))
                .bind_lvalue_const()
            )
            .as_ptr())
            .minor)
                == (1))
        )
    };
    let mut downloads: Map<
        table29_member_operator_Version,
        (table29_member_operator_Version, i32),
    > = Map::new();
    let _dtor_downloads = std::mem::DropGuard::new(&raw mut downloads, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*(((downloads).subscript(&(new_version), || 0_i32)).as_ptr() as *mut i32)) = 7;
    (*(((downloads).subscript(&(old_version), || 0_i32)).as_ptr() as *mut i32)) = 3;
    (*(((downloads).subscript(&(new_version), || 0_i32)).as_ptr() as *mut i32)) += 1;
    assert!((((downloads).len()) == (2_usize)));
    {
        temporary!(__tmp_39: BidirectionalIterator<(table29_member_operator_Version, i32)> = ZeroInitialization::zero_init());
        assert!(
            ((*(((&raw const (*(Indirection::indirection(
                (temporary!(__tmp_39, (&raw mut __tmp_39).write((downloads).begin())))
                    .bind_lvalue_const()
            )
            .as_ptr()
                as *const (table29_member_operator_Version, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (3))
        )
    };
    assert!((((downloads).subscript(&(new_version), || 0_i32).read()) == (8)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_other_operator_shapes_Weight {
    pub grams: i32,
}
impl table29_other_operator_shapes_Weight {
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        mut other: table29_other_operator_shapes_Weight,
    ) -> bool {
        let this = (this.as_ptr() as *const table29_other_operator_shapes_Weight);
        return (((*this).grams) < (other.grams));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_other_operator_shapes_Height {
    pub millimeters: i32,
}
pub unsafe fn operator_lt_4(
    lhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
    rhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
) -> bool {
    let lhs = (lhs.as_ptr() as *const table29_other_operator_shapes_Height);
    let rhs = (rhs.as_ptr() as *const table29_other_operator_shapes_Height);
    return (((*lhs).millimeters) < ((*rhs).millimeters));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_other_operator_shapes_Depth {
    pub millimeters: i32,
}
impl table29_other_operator_shapes_Depth {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const table29_other_operator_shapes_Depth);
        let other = (other.as_ptr() as *const table29_other_operator_shapes_Depth);
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).millimeters),
            &((*other).millimeters),
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_other_operator_shapes_Length {
    pub meters: i32,
}
impl table29_other_operator_shapes_Length {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const table29_other_operator_shapes_Length);
        let _a0 = (_a0.as_ptr() as *const table29_other_operator_shapes_Length);
        {
            let mut cmp: libcc2rs::StrongOrdering = libcc2rs::StrongOrdering::from(
                std::cmp::Ord::cmp(&((*this).meters), &((*_a0).meters)),
            );
            if !(libcc2rs::is_eq((cmp))) {
                return cmp;
            }
        }
        return (*(((&raw const libcc2rs::STRONG_ORDERING_EQUAL).bind_lvalue_const()).as_ptr()
            as *const libcc2rs::StrongOrdering));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<table29_other_operator_shapes_Length>>,
    ) -> bool {
        let this = (this.as_ptr() as *const table29_other_operator_shapes_Length);
        let _a0 = (_a0.as_ptr() as *const table29_other_operator_shapes_Length);
        return (((*this).meters) == ((*_a0).meters));
    }
}
pub unsafe fn test_5() {
    {
        temporary!(__tmp_40: table29_other_operator_shapes_Weight = ZeroInitialization::zero_init());
        temporary!(__tmp_41: table29_other_operator_shapes_Weight = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_40 = table29_other_operator_shapes_Weight { grams: 3 });
                temporary!(__tmp_41 = table29_other_operator_shapes_Weight { grams: 5 });
                (*(({
                    let __a: *const _ = (&mut __tmp_40);
                    let __b: *const _ = (&mut __tmp_41);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b.bind_lvalue_const()
                    } else {
                        __a.bind_lvalue_const()
                    }
                })
                .as_ptr() as *const table29_other_operator_shapes_Weight))
                    .grams
            }) == (5))
        )
    };
    {
        temporary!(__tmp_42: table29_other_operator_shapes_Height = ZeroInitialization::zero_init());
        temporary!(__tmp_43: table29_other_operator_shapes_Height = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_42 = table29_other_operator_shapes_Height { millimeters: 30 });
                temporary!(__tmp_43 = table29_other_operator_shapes_Height { millimeters: 50 });
                (*(({
                    let __a: *const _ = (&mut __tmp_42);
                    let __b: *const _ = (&mut __tmp_43);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b.bind_lvalue_const()
                    } else {
                        __a.bind_lvalue_const()
                    }
                })
                .as_ptr() as *const table29_other_operator_shapes_Height))
                    .millimeters
            }) == (30))
        )
    };
    {
        temporary!(__tmp_44: table29_other_operator_shapes_Depth = ZeroInitialization::zero_init());
        temporary!(__tmp_45: table29_other_operator_shapes_Depth = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_44 = table29_other_operator_shapes_Depth { millimeters: 7 });
                temporary!(__tmp_45 = table29_other_operator_shapes_Depth { millimeters: 4 });
                (*(({
                    let __a: *const _ = (&mut __tmp_44);
                    let __b: *const _ = (&mut __tmp_45);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b.bind_lvalue_const()
                    } else {
                        __a.bind_lvalue_const()
                    }
                })
                .as_ptr() as *const table29_other_operator_shapes_Depth))
                    .millimeters
            }) == (7))
        )
    };
    {
        temporary!(__tmp_46: table29_other_operator_shapes_Length = ZeroInitialization::zero_init());
        temporary!(__tmp_47: table29_other_operator_shapes_Length = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_46 = table29_other_operator_shapes_Length { meters: 2 });
                temporary!(__tmp_47 = table29_other_operator_shapes_Length { meters: 9 });
                (*(({
                    let __a: *const _ = (&mut __tmp_46);
                    let __b: *const _ = (&mut __tmp_47);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b.bind_lvalue_const()
                    } else {
                        __a.bind_lvalue_const()
                    }
                })
                .as_ptr() as *const table29_other_operator_shapes_Length))
                    .meters
            }) == (2))
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_result_convertible_to_bool_Truth {
    pub value: bool,
}
impl table29_result_convertible_to_bool_Truth {
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const table29_result_convertible_to_bool_Truth);
        return (*this).value;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_result_convertible_to_bool_Priority {
    pub level: i32,
}
impl table29_result_convertible_to_bool_Priority {
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<table29_result_convertible_to_bool_Priority>>,
    ) -> table29_result_convertible_to_bool_Truth {
        let this = (this.as_ptr() as *const table29_result_convertible_to_bool_Priority);
        let other = (other.as_ptr() as *const table29_result_convertible_to_bool_Priority);
        return table29_result_convertible_to_bool_Truth {
            value: (((*this).level) < ((*other).level)),
        };
    }
}
pub unsafe fn test_6() {
    {
        temporary!(__tmp_48: table29_result_convertible_to_bool_Priority = ZeroInitialization::zero_init());
        temporary!(__tmp_49: table29_result_convertible_to_bool_Priority = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_48 = table29_result_convertible_to_bool_Priority { level: 2 });
                temporary!(__tmp_49 = table29_result_convertible_to_bool_Priority { level: 6 });
                (*(({
                    let __a: *const _ = (&mut __tmp_48);
                    let __b: *const _ = (&mut __tmp_49);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b.bind_lvalue_const()
                    } else {
                        __a.bind_lvalue_const()
                    }
                })
                .as_ptr() as *const table29_result_convertible_to_bool_Priority))
                    .level
            }) == (6))
        )
    };
    {
        temporary!(__tmp_50: table29_result_convertible_to_bool_Priority = ZeroInitialization::zero_init());
        temporary!(__tmp_51: table29_result_convertible_to_bool_Priority = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_50 = table29_result_convertible_to_bool_Priority { level: 2 });
                temporary!(__tmp_51 = table29_result_convertible_to_bool_Priority { level: 6 });
                (*(({
                    let __a: *const _ = (&mut __tmp_50);
                    let __b: *const _ = (&mut __tmp_51);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b.bind_lvalue_const()
                    } else {
                        __a.bind_lvalue_const()
                    }
                })
                .as_ptr() as *const table29_result_convertible_to_bool_Priority))
                    .level
            }) == (2))
        )
    };
    object!(
        priorities,
        (CxxVector<table29_result_convertible_to_bool_Priority>),
        |priorities| Constructor::construct(
            (priorities),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    table29_result_convertible_to_bool_Priority { level: 5 },
                    table29_result_convertible_to_bool_Priority { level: 1 },
                    table29_result_convertible_to_bool_Priority { level: 3 },
                ]) as *const table29_result_convertible_to_bool_Priority),
                3
            )))
                .bind_parameter_object(),)
        )
    );
    {
        temporary!(__tmp_52: RandomAccessIterator<table29_result_convertible_to_bool_Priority> = ZeroInitialization::zero_init());
        temporary!(__tmp_53: RandomAccessIterator<table29_result_convertible_to_bool_Priority> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_52,
                (&raw mut __tmp_52).write(CxxVector::begin((&mut priorities).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_53,
                (&raw mut __tmp_53).write(CxxVector::end((&mut priorities).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut table29_result_convertible_to_bool_Priority {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const table29_result_convertible_to_bool_Priority;
                let __b = __at(__y) as *const table29_result_convertible_to_bool_Priority;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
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
    };
    assert!(
        (((*((CxxVector::element((&mut priorities).bind_lvalue(), (0_usize))).as_ptr()
            as *mut table29_result_convertible_to_bool_Priority))
            .level)
            == (1))
    );
    assert!(
        (((*((CxxVector::element((&mut priorities).bind_lvalue(), (1_usize))).as_ptr()
            as *mut table29_result_convertible_to_bool_Priority))
            .level)
            == (3))
    );
    assert!(
        (((*((CxxVector::element((&mut priorities).bind_lvalue(), (2_usize))).as_ptr()
            as *mut table29_result_convertible_to_bool_Priority))
            .level)
            == (5))
    );
    {
        temporary!(__tmp_55: RandomAccessIterator<table29_result_convertible_to_bool_Priority> = ZeroInitialization::zero_init());
        temporary!(__tmp_56: RandomAccessIterator<table29_result_convertible_to_bool_Priority> = ZeroInitialization::zero_init());
        temporary!(__tmp_54: RandomAccessIterator<table29_result_convertible_to_bool_Priority> = ZeroInitialization::zero_init());
        assert!(
            (((*Indirection::indirection(
                (temporary!(__tmp_54, {
                    let __it = (temporary!(
                        __tmp_55,
                        (&raw mut __tmp_55)
                            .write(CxxVector::begin((&mut priorities).bind_lvalue()))
                    ))
                    .bind_parameter_object()
                    .as_ptr();
                    let __last = (temporary!(
                        __tmp_56,
                        (&raw mut __tmp_56).write(CxxVector::end((&mut priorities).bind_lvalue()))
                    ))
                    .bind_parameter_object()
                    .as_ptr();
                    Constructor::construct((&raw mut __tmp_54), (__it.bind_lvalue_const(),));
                    if NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            if LessThanComparable::is_less(
                                Indirection::indirection((&raw mut __tmp_54).bind_lvalue_const()),
                                Indirection::indirection(__it.bind_lvalue_const()),
                            ) {
                                CopyAssignable::copy_assign(
                                    (&raw mut __tmp_54).bind_lvalue(),
                                    __it.bind_lvalue_const(),
                                );
                            }
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                    }
                }))
                .bind_lvalue_const()
            )
            .as_ptr())
            .level)
                == (5))
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct pairs_spec_p3_members_order_pairs_Rank {
    pub value: i32,
}
impl pairs_spec_p3_members_order_pairs_Rank {
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
    ) -> bool {
        let this = (this.as_ptr() as *const pairs_spec_p3_members_order_pairs_Rank);
        let other = (other.as_ptr() as *const pairs_spec_p3_members_order_pairs_Rank);
        return (((*this).value) < ((*other).value));
    }
}
pub unsafe fn test_7() {
    let mut low: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 1 }), (9));
    let mut high: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 2 }), (0));
    let mut high_later: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 2 }), (5));
    assert!(
        (LessThanComparable::is_less(
            (&mut low).bind_lvalue_const(),
            (&mut high).bind_lvalue_const()
        ))
    );
    assert!(
        (LessThanComparable::is_less(
            (&mut high).bind_lvalue_const(),
            (&mut high_later).bind_lvalue_const()
        ))
    );
    assert!(
        (LessThanComparable::is_less(
            (&mut low).bind_lvalue_const(),
            (&mut high_later).bind_lvalue_const()
        ))
    );
    assert!(
        (!LessThanComparable::is_less(
            (&mut high).bind_lvalue_const(),
            (&mut low).bind_lvalue_const()
        ))
    );
    assert!(
        (!LessThanComparable::is_less(
            (&mut high_later).bind_lvalue_const(),
            (&mut high).bind_lvalue_const()
        ))
    );
    assert!(
        (!(LessThanComparable::is_less(
            (&mut high).bind_lvalue_const(),
            (&mut low).bind_lvalue_const()
        )))
    );
    assert!(
        ((*(((&raw const (*((({
            let __a: *const _ = (&mut low);
            let __b: *const _ = (&mut high);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_ptr()
            as *const (pairs_spec_p3_members_order_pairs_Rank, i32))
            as *const (pairs_spec_p3_members_order_pairs_Rank, i32)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *const i32))
            == (0))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    test_3();
    test_5();
    test_6();
    test_7();
    return 0;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for table28_equal_operator_Ticket
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for table28_equal_operator_Ticket
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *mut Self);
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl AssignableFrom<LvalueRef<Self>> for table28_equal_operator_Ticket {
    unsafe fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = (lhs.as_ptr() as *mut Self);
        let rhs = (rhs.as_ptr() as *mut Self);
        LvalueRef::bind({
            (*lhs) = (*rhs);
            lhs
        })
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for table28_result_convertible_to_bool_Ticket
{
    type EqualResult = table28_result_convertible_to_bool_Truth;
    unsafe fn equal(
        __return: *mut table28_result_convertible_to_bool_Truth,
        a: LvalueRef<Self>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Cpp17EqualityComparable<i32, LvalueRef<Self>, LvalueRef<Const<i32>>>
    for table28_result_convertible_to_bool_Badge
{
    type EqualResult = table28_result_convertible_to_bool_Truth;
    unsafe fn equal(
        __return: *mut table28_result_convertible_to_bool_Truth,
        a: LvalueRef<Self>,
        b: LvalueRef<Const<i32>>,
    ) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *const i32);
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_member_operator_Version
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for table29_member_operator_Version
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *mut Self);
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_other_operator_shapes_Weight
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_lt(LvalueRef::bind(&raw const (*a)), (*b)));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_other_operator_shapes_Height
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _lhs: *const Self = a;
                operator_lt_4(LvalueRef::bind(_lhs), LvalueRef::bind(b))
            }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_other_operator_shapes_Depth
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(libcc2rs::is_lt(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_other_operator_shapes_Length
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(libcc2rs::is_lt(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for table29_result_convertible_to_bool_Priority
{
    type Result = table29_result_convertible_to_bool_Truth;
    unsafe fn less(
        __return: *mut table29_result_convertible_to_bool_Truth,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for table29_result_convertible_to_bool_Priority
{
    type Result = table29_result_convertible_to_bool_Truth;
    unsafe fn less(
        __return: *mut table29_result_convertible_to_bool_Truth,
        a: LvalueRef<Self>,
        b: LvalueRef<Self>,
    ) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *mut Self);
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for pairs_spec_p3_members_order_pairs_Rank
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl ConvertibleTo<bool> for table28_result_convertible_to_bool_Truth {
    unsafe fn convert(__return: *mut bool, from: RvalueRef<Self>) {
        let from = (from.as_ptr() as *mut Self);
        __return.write(Self::to_bool(LvalueRef::bind(&(*from))));
    }
}
impl ConvertibleTo<bool> for table29_result_convertible_to_bool_Truth {
    unsafe fn convert(__return: *mut bool, from: RvalueRef<Self>) {
        let from = (from.as_ptr() as *mut Self);
        __return.write(Self::to_bool(LvalueRef::bind(&(*from))));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table28_equal_operator_Ticket {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table28_result_convertible_to_bool_Ticket {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table28_result_convertible_to_bool_Badge {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table29_member_operator_Version {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for table29_result_convertible_to_bool_Priority {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for table28_equal_operator_Ticket {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for table28_result_convertible_to_bool_Ticket {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for table28_result_convertible_to_bool_Badge {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for table29_member_operator_Version {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for table29_result_convertible_to_bool_Priority {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const less_calls_2);
}
