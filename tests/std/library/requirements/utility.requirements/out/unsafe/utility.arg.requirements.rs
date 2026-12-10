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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table28_equal_operator_Ticket {
    pub number: i32,
}
impl table28_equal_operator_Ticket {
    pub unsafe fn operator_eq(
        this: *const Self,
        other: *const table28_equal_operator_Ticket,
    ) -> bool {
        return (((*this).number) == ((*other).number));
    }
}
operators!(
    table28_equal_operator_Ticket,
    is_equal =
        |__lhs, __rhs| { table28_equal_operator_Ticket::operator_eq(&raw const (*__lhs), __rhs,) },
    is_not_equal = |__lhs, __rhs| {
        !(table28_equal_operator_Ticket::operator_eq(&raw const (*__lhs), __rhs))
    },
);
pub unsafe fn test_0() {
    object!(
        tickets,
        CxxVector<table28_equal_operator_Ticket>,
        |tickets| {
            temporary!(__tmp_1: [ table28_equal_operator_Ticket ; 5] );
            temporary!(__tmp_0: CxxInitializerList<table28_equal_operator_Ticket> );
            Constructor::constructor(
                (tickets),
                (({
                    temporary!(
                        __tmp_0 = CxxInitializerList::new(
                            ({
                                temporary!(
                                    __tmp_1 = [
                                        table28_equal_operator_Ticket { number: 4 },
                                        table28_equal_operator_Ticket { number: 4 },
                                        table28_equal_operator_Ticket { number: 7 },
                                        table28_equal_operator_Ticket { number: 9 },
                                        table28_equal_operator_Ticket { number: 9 },
                                    ]
                                );
                                &mut __tmp_1
                            } as *const table28_equal_operator_Ticket),
                            5
                        )
                    );
                    &mut __tmp_0
                })
                .bind_parameter_object(),),
            )
        }
    );
    {
        temporary!(__tmp_6: table28_equal_operator_Ticket );
        temporary!(__tmp_2: RandomAccessIterator<table28_equal_operator_Ticket> );
        assert!(
            (((*Indirection::indirection(
                ({
                    temporary!(
                        __tmp_2 = match (
                            { CxxVector::begin((&mut tickets).bind_lvalue()) },
                            { CxxVector::end((&mut tickets).bind_lvalue()) },
                            ({
                                temporary!(__tmp_6 = table28_equal_operator_Ticket { number: 7 });
                                &mut __tmp_6
                            } as *const table28_equal_operator_Ticket),
                        ) {
                            (mut __tmp_3, mut __tmp_4, __tmp_5) => {
                                {
                                    let mut __it = (__tmp_3).clone();
                                    while NotEqualComparable::is_not_equal(
                                        (&__it).bind_lvalue_const(),
                                        (&__tmp_4).bind_lvalue_const(),
                                    ) && !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection((&__it).bind_lvalue_const())
                                            .as_ptr()
                                            .bind_lvalue_const(),
                                        (&(*__tmp_5)).bind_lvalue_const(),
                                    ) {
                                        PrefixIncrement::prefix_increment(
                                            (&raw mut __it).bind_lvalue(),
                                        );
                                    }
                                    __it
                                }
                            }
                        }
                    );
                    &mut __tmp_2
                })
                .bind_lvalue_const()
            )
            .as_ptr())
            .number)
                == (7))
        )
    };
    {
        temporary!(__tmp_11: table28_equal_operator_Ticket );
        temporary!(__tmp_7: RandomAccessIterator<table28_equal_operator_Ticket> );
        temporary!(__tmp_12: RandomAccessIterator<table28_equal_operator_Ticket> );
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                temporary!(
                    __tmp_7 = match (
                        { CxxVector::begin((&mut tickets).bind_lvalue()) },
                        { CxxVector::end((&mut tickets).bind_lvalue()) },
                        ({
                            temporary!(__tmp_11 = table28_equal_operator_Ticket { number: 5 });
                            &mut __tmp_11
                        } as *const table28_equal_operator_Ticket),
                    ) {
                        (mut __tmp_8, mut __tmp_9, __tmp_10) => {
                            {
                                let mut __it = (__tmp_8).clone();
                                while NotEqualComparable::is_not_equal(
                                    (&__it).bind_lvalue_const(),
                                    (&__tmp_9).bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection((&__it).bind_lvalue_const())
                                        .as_ptr()
                                        .bind_lvalue_const(),
                                    (&(*__tmp_10)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __it).bind_lvalue(),
                                    );
                                }
                                __it
                            }
                        }
                    }
                );
                &mut __tmp_7
            })
            .bind_lvalue_const(),
            ({
                temporary!(__tmp_12 = CxxVector::end((&mut tickets).bind_lvalue()));
                &mut __tmp_12
            })
            .bind_lvalue_const()
        ))
    };
    let mut last: RandomAccessIterator<table28_equal_operator_Ticket> = {
        let mut __tmp_13 = { CxxVector::begin((&mut tickets).bind_lvalue()) };
        let mut __tmp_14 = { CxxVector::end((&mut tickets).bind_lvalue()) };
        if Cpp17EqualityComparable::is_equal(
            (&__tmp_13).bind_lvalue_const(),
            (&__tmp_14).bind_lvalue_const(),
        ) {
            (__tmp_14).clone()
        } else {
            let mut __write = copy_constructed(&raw const __tmp_13);
            let mut __it = (__tmp_13).clone();
            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
            while NotEqualComparable::is_not_equal(
                (&__it).bind_lvalue_const(),
                (&__tmp_14).bind_lvalue_const(),
            ) {
                if !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection((&__write).bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    Indirection::indirection((&__it).bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment((&raw mut __write).bind_lvalue());
                    *Indirection::indirection((&__write).bind_lvalue_const()).as_ptr() =
                        (*Indirection::indirection((&__it).bind_lvalue_const()).as_ptr()).clone();
                }
                PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
            }
            PrefixIncrement::prefix_increment((&raw mut __write).bind_lvalue());
            __write
        }
    };
    assert!(
        ((((*CxxVector::element((&mut tickets).bind_lvalue(), 0_usize)).number) == (4))
            && (((*CxxVector::element((&mut tickets).bind_lvalue(), 1_usize)).number) == (7)))
            && (((*CxxVector::element((&mut tickets).bind_lvalue(), 2_usize)).number) == (9))
    );
    PrefixIncrement::prefix_increment((&mut last).bind_lvalue()).as_ptr();
    {
        temporary!(__tmp_15: RandomAccessIterator<table28_equal_operator_Ticket> );
        assert!(NotEqualComparable::is_not_equal(
            (&mut last).bind_lvalue_const(),
            ({
                temporary!(__tmp_15 = CxxVector::end((&mut tickets).bind_lvalue()));
                &mut __tmp_15
            })
            .bind_lvalue_const()
        ))
    };
    PrefixIncrement::prefix_increment((&mut last).bind_lvalue()).as_ptr();
    {
        temporary!(__tmp_16: RandomAccessIterator<table28_equal_operator_Ticket> );
        assert!(Cpp17EqualityComparable::is_equal(
            (&mut last).bind_lvalue_const(),
            ({
                temporary!(__tmp_16 = CxxVector::end((&mut tickets).bind_lvalue()));
                &mut __tmp_16
            })
            .bind_lvalue_const()
        ))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table28_result_convertible_to_bool_Truth {
    pub value: bool,
}
impl table28_result_convertible_to_bool_Truth {
    pub unsafe fn to_bool(this: *const Self) -> bool {
        return (*this).value;
    }
}
operators!(
    table28_result_convertible_to_bool_Truth,
    is_equal = |__lhs, __rhs| {
        ((table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) as i32)
            == (table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) as i32))
    },
    is_not_equal = |__lhs, __rhs| {
        ((table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) as i32)
            != (table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) as i32))
    },
    is_less = |__lhs, __rhs| {
        ((table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) as i32)
            < (table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) as i32))
    },
    is_greater = |__lhs, __rhs| {
        ((table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) as i32)
            > (table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) as i32))
    },
    is_less_equal = |__lhs, __rhs| {
        ((table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) as i32)
            <= (table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) as i32))
    },
    is_greater_equal = |__lhs, __rhs| {
        ((table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) as i32)
            >= (table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) as i32))
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) as i32),
            &(table28_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) as i32),
        ))
    },
);
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table28_result_convertible_to_bool_Ticket {
    pub number: i32,
}
impl table28_result_convertible_to_bool_Ticket {
    pub unsafe fn operator_eq(
        this: *const Self,
        other: *const table28_result_convertible_to_bool_Ticket,
    ) -> table28_result_convertible_to_bool_Truth {
        return table28_result_convertible_to_bool_Truth {
            value: (((*this).number) == ((*other).number)),
        };
    }
}
operators!(
    table28_result_convertible_to_bool_Ticket,
    equal = |__return, __lhs, __rhs| -> table28_result_convertible_to_bool_Truth {
        __return.write(table28_result_convertible_to_bool_Ticket::operator_eq(
            &raw const (*__lhs),
            __rhs,
        ));
    },
    is_equal = |__lhs, __rhs| {
        {
            temporary!(__tmp_17: table28_result_convertible_to_bool_Truth );
            table28_result_convertible_to_bool_Truth::to_bool(
                &(*{
                    temporary!(
                        __tmp_17 = table28_result_convertible_to_bool_Ticket::operator_eq(
                            &raw const (*__lhs),
                            __rhs,
                        )
                    );
                    &mut __tmp_17
                }),
            )
        }
    },
);
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table28_result_convertible_to_bool_Badge {
    pub id: i32,
}
impl table28_result_convertible_to_bool_Badge {
    pub unsafe fn operator_eq(
        this: *const Self,
        other: *const i32,
    ) -> table28_result_convertible_to_bool_Truth {
        return table28_result_convertible_to_bool_Truth {
            value: (((*this).id) == (*other)),
        };
    }
}
operators!(
    table28_result_convertible_to_bool_Badge,
    i32,
    equal = |__return, __lhs, __rhs| -> table28_result_convertible_to_bool_Truth {
        __return.write(table28_result_convertible_to_bool_Badge::operator_eq(
            &raw const (*__lhs),
            __rhs,
        ));
    },
    is_equal = |__lhs, __rhs| {
        {
            temporary!(__tmp_18: table28_result_convertible_to_bool_Truth );
            table28_result_convertible_to_bool_Truth::to_bool(
                &(*{
                    temporary!(
                        __tmp_18 = table28_result_convertible_to_bool_Badge::operator_eq(
                            &raw const (*__lhs),
                            __rhs,
                        )
                    );
                    &mut __tmp_18
                }),
            )
        }
    },
);
pub unsafe fn test_1() {
    object!(
        tickets,
        CxxVector<table28_result_convertible_to_bool_Ticket>,
        |tickets| {
            temporary!(__tmp_20: [ table28_result_convertible_to_bool_Ticket ; 3] );
            temporary!(__tmp_19: CxxInitializerList<table28_result_convertible_to_bool_Ticket> );
            Constructor::constructor(
                (tickets),
                (({
                    temporary!(
                        __tmp_19 = CxxInitializerList::new(
                            ({
                                temporary!(
                                    __tmp_20 = [
                                        table28_result_convertible_to_bool_Ticket { number: 4 },
                                        table28_result_convertible_to_bool_Ticket { number: 7 },
                                        table28_result_convertible_to_bool_Ticket { number: 9 },
                                    ]
                                );
                                &mut __tmp_20
                            }
                                as *const table28_result_convertible_to_bool_Ticket),
                            3
                        )
                    );
                    &mut __tmp_19
                })
                .bind_parameter_object(),),
            )
        }
    );
    {
        temporary!(__tmp_25: table28_result_convertible_to_bool_Ticket );
        temporary!(__tmp_21: RandomAccessIterator<table28_result_convertible_to_bool_Ticket> );
        assert!(
            (((*Indirection::indirection(
                ({
                    temporary!(
                        __tmp_21 = match (
                            { CxxVector::begin((&mut tickets).bind_lvalue()) },
                            { CxxVector::end((&mut tickets).bind_lvalue()) },
                            ({
                                temporary!(
                                    __tmp_25 =
                                        table28_result_convertible_to_bool_Ticket { number: 9 }
                                );
                                &mut __tmp_25
                            }
                                as *const table28_result_convertible_to_bool_Ticket),
                        ) {
                            (mut __tmp_22, mut __tmp_23, __tmp_24) => {
                                {
                                    let mut __it = (__tmp_22).clone();
                                    while NotEqualComparable::is_not_equal(
                                        (&__it).bind_lvalue_const(),
                                        (&__tmp_23).bind_lvalue_const(),
                                    ) && !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection((&__it).bind_lvalue_const())
                                            .as_ptr()
                                            .bind_lvalue_const(),
                                        (&(*__tmp_24)).bind_lvalue_const(),
                                    ) {
                                        PrefixIncrement::prefix_increment(
                                            (&raw mut __it).bind_lvalue(),
                                        );
                                    }
                                    __it
                                }
                            }
                        }
                    );
                    &mut __tmp_21
                })
                .bind_lvalue_const()
            )
            .as_ptr())
            .number)
                == (9))
        )
    };
    {
        temporary!(__tmp_30: table28_result_convertible_to_bool_Ticket );
        temporary!(__tmp_26: RandomAccessIterator<table28_result_convertible_to_bool_Ticket> );
        temporary!(__tmp_31: RandomAccessIterator<table28_result_convertible_to_bool_Ticket> );
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                temporary!(
                    __tmp_26 = match (
                        { CxxVector::begin((&mut tickets).bind_lvalue()) },
                        { CxxVector::end((&mut tickets).bind_lvalue()) },
                        ({
                            temporary!(
                                __tmp_30 = table28_result_convertible_to_bool_Ticket { number: 5 }
                            );
                            &mut __tmp_30
                        }
                            as *const table28_result_convertible_to_bool_Ticket),
                    ) {
                        (mut __tmp_27, mut __tmp_28, __tmp_29) => {
                            {
                                let mut __it = (__tmp_27).clone();
                                while NotEqualComparable::is_not_equal(
                                    (&__it).bind_lvalue_const(),
                                    (&__tmp_28).bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection((&__it).bind_lvalue_const())
                                        .as_ptr()
                                        .bind_lvalue_const(),
                                    (&(*__tmp_29)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __it).bind_lvalue(),
                                    );
                                }
                                __it
                            }
                        }
                    }
                );
                &mut __tmp_26
            })
            .bind_lvalue_const(),
            ({
                temporary!(__tmp_31 = CxxVector::end((&mut tickets).bind_lvalue()));
                &mut __tmp_31
            })
            .bind_lvalue_const()
        ))
    };
    object!(
        badges,
        CxxVector<table28_result_convertible_to_bool_Badge>,
        |badges| {
            temporary!(__tmp_33: [ table28_result_convertible_to_bool_Badge ; 3] );
            temporary!(__tmp_32: CxxInitializerList<table28_result_convertible_to_bool_Badge> );
            Constructor::constructor(
                (badges),
                (({
                    temporary!(
                        __tmp_32 = CxxInitializerList::new(
                            ({
                                temporary!(
                                    __tmp_33 = [
                                        table28_result_convertible_to_bool_Badge { id: 1 },
                                        table28_result_convertible_to_bool_Badge { id: 2 },
                                        table28_result_convertible_to_bool_Badge { id: 3 },
                                    ]
                                );
                                &mut __tmp_33
                            }
                                as *const table28_result_convertible_to_bool_Badge),
                            3
                        )
                    );
                    &mut __tmp_32
                })
                .bind_parameter_object(),),
            )
        }
    );
    {
        temporary!(__tmp_38: i32 );
        temporary!(__tmp_34: RandomAccessIterator<table28_result_convertible_to_bool_Badge> );
        assert!(
            (((*Indirection::indirection(
                ({
                    temporary!(
                        __tmp_34 = match (
                            { CxxVector::begin((&mut badges).bind_lvalue()) },
                            { CxxVector::end((&mut badges).bind_lvalue()) },
                            ({
                                temporary!(__tmp_38 = 2);
                                &mut __tmp_38
                            } as *const i32),
                        ) {
                            (mut __tmp_35, mut __tmp_36, __tmp_37) => {
                                {
                                    let mut __it = (__tmp_35).clone();
                                    while NotEqualComparable::is_not_equal(
                                        (&__it).bind_lvalue_const(),
                                        (&__tmp_36).bind_lvalue_const(),
                                    ) && !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection((&__it).bind_lvalue_const())
                                            .as_ptr()
                                            .bind_lvalue_const(),
                                        (&(*__tmp_37)).bind_lvalue_const(),
                                    ) {
                                        PrefixIncrement::prefix_increment(
                                            (&raw mut __it).bind_lvalue(),
                                        );
                                    }
                                    __it
                                }
                            }
                        }
                    );
                    &mut __tmp_34
                })
                .bind_lvalue_const()
            )
            .as_ptr())
            .id) == (2))
        )
    };
    {
        temporary!(__tmp_43: i32 );
        temporary!(__tmp_39: RandomAccessIterator<table28_result_convertible_to_bool_Badge> );
        temporary!(__tmp_44: RandomAccessIterator<table28_result_convertible_to_bool_Badge> );
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                temporary!(
                    __tmp_39 = match (
                        { CxxVector::begin((&mut badges).bind_lvalue()) },
                        { CxxVector::end((&mut badges).bind_lvalue()) },
                        ({
                            temporary!(__tmp_43 = 8);
                            &mut __tmp_43
                        } as *const i32),
                    ) {
                        (mut __tmp_40, mut __tmp_41, __tmp_42) => {
                            {
                                let mut __it = (__tmp_40).clone();
                                while NotEqualComparable::is_not_equal(
                                    (&__it).bind_lvalue_const(),
                                    (&__tmp_41).bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection((&__it).bind_lvalue_const())
                                        .as_ptr()
                                        .bind_lvalue_const(),
                                    (&(*__tmp_42)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __it).bind_lvalue(),
                                    );
                                }
                                __it
                            }
                        }
                    }
                );
                &mut __tmp_39
            })
            .bind_lvalue_const(),
            ({
                temporary!(__tmp_44 = CxxVector::end((&mut badges).bind_lvalue()));
                &mut __tmp_44
            })
            .bind_lvalue_const()
        ))
    };
}
pub static mut less_calls_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_2))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_member_operator_Version {
    pub major: i32,
    pub minor: i32,
}
impl table29_member_operator_Version {
    pub unsafe fn operator_lt(
        this: *const Self,
        other: *const table29_member_operator_Version,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_2)).prefix_inc();
        return (((*this).major) < ((*other).major))
            || ((((*this).major) == ((*other).major)) && (((*this).minor) < ((*other).minor)));
    }
}
operators!(
    table29_member_operator_Version,
    is_less = |__lhs, __rhs| {
        table29_member_operator_Version::operator_lt(&raw const (*__lhs), __rhs)
    },
);
pub unsafe fn test_3() {
    let mut old_version: table29_member_operator_Version =
        table29_member_operator_Version { major: 1, minor: 4 };
    let mut new_version: table29_member_operator_Version =
        table29_member_operator_Version { major: 2, minor: 0 };
    assert!(
        (((*{
            let __a: *const _ = &mut old_version;
            let __b: *const _ = &mut new_version;
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        })
        .major)
            == (2))
    );
    assert!(
        (((*{
            let __a: *const _ = &mut old_version;
            let __b: *const _ = &mut new_version;
            if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        })
        .major)
            == (1))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_2)) == (2)));
    object!(
        versions,
        CxxVector<table29_member_operator_Version>,
        |versions| {
            temporary!(__tmp_46: [ table29_member_operator_Version ; 3] );
            temporary!(__tmp_45: CxxInitializerList<table29_member_operator_Version> );
            Constructor::constructor(
                (versions),
                (({
                    temporary!(
                        __tmp_45 = CxxInitializerList::new(
                            ({
                                temporary!(
                                    __tmp_46 = [
                                        table29_member_operator_Version { major: 2, minor: 1 },
                                        table29_member_operator_Version { major: 1, minor: 9 },
                                        table29_member_operator_Version { major: 2, minor: 0 },
                                    ]
                                );
                                &mut __tmp_46
                            }
                                as *const table29_member_operator_Version),
                            3
                        )
                    );
                    &mut __tmp_45
                })
                .bind_parameter_object(),),
            )
        }
    );
    {
        let mut __tmp_47 = { CxxVector::begin((&mut versions).bind_lvalue()) };
        let mut __n: isize = 0;
        Subtraction::subtraction(
            &raw mut __n,
            (&CxxVector::end((&mut versions).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_47).bind_lvalue_const(),
        );
        let __at = |__i: isize| -> *mut table29_member_operator_Version {
            Subscripting::subscripting((&__tmp_47).bind_lvalue_const(), (&__i).bind_lvalue_const())
                .as_ptr()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x) as *const table29_member_operator_Version;
            let __b = __at(__y) as *const table29_member_operator_Version;
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                std::cmp::Ordering::Less
            } else if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
            {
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
    };
    assert!(
        (((*CxxVector::element((&mut versions).bind_lvalue(), 0_usize)).major) == (1))
            && (((*CxxVector::element((&mut versions).bind_lvalue(), 0_usize)).minor) == (9))
    );
    assert!(
        (((*CxxVector::element((&mut versions).bind_lvalue(), 1_usize)).major) == (2))
            && (((*CxxVector::element((&mut versions).bind_lvalue(), 1_usize)).minor) == (0))
    );
    assert!(
        (((*CxxVector::element((&mut versions).bind_lvalue(), 2_usize)).major) == (2))
            && (((*CxxVector::element((&mut versions).bind_lvalue(), 2_usize)).minor) == (1))
    );
    {
        temporary!(__tmp_48: RandomAccessIterator<table29_member_operator_Version> );
        assert!(
            (((*Indirection::indirection(
                ({
                    temporary!(
                        __tmp_48 = {
                            let mut __tmp_49 = { CxxVector::begin((&mut versions).bind_lvalue()) };
                            let mut __tmp_50 = { CxxVector::end((&mut versions).bind_lvalue()) };
                            let mut __best = copy_constructed(&raw const __tmp_49);
                            if NotEqualComparable::is_not_equal(
                                (&__tmp_49).bind_lvalue_const(),
                                (&__tmp_50).bind_lvalue_const(),
                            ) {
                                let mut __it = (__tmp_49).clone();
                                PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    (&__it).bind_lvalue_const(),
                                    (&__tmp_50).bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection((&__best).bind_lvalue_const())
                                            .as_ptr()
                                            .bind_lvalue_const(),
                                        Indirection::indirection((&__it).bind_lvalue_const())
                                            .as_ptr()
                                            .bind_lvalue_const(),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            &raw mut __best,
                                            (&raw const __it).bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __it).bind_lvalue(),
                                    );
                                }
                            }
                            __best
                        }
                    );
                    &mut __tmp_48
                })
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
    (*downloads.subscript(&new_version, || 0_i32)) = 7;
    (*downloads.subscript(&old_version, || 0_i32)) = 3;
    (*downloads.subscript(&new_version, || 0_i32)) += 1;
    assert!(((downloads.len()) == (2_usize)));
    {
        temporary!(__tmp_51: BidirectionalIterator<(table29_member_operator_Version, i32)> );
        assert!(
            (((*Indirection::indirection(
                ({
                    temporary!(__tmp_51 = downloads.begin());
                    &mut __tmp_51
                })
                .bind_lvalue_const()
            )
            .as_ptr())
            .1) == (3))
        )
    };
    assert!(((*downloads.subscript(&new_version, || 0_i32)) == (8)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_other_operator_shapes_Weight {
    pub grams: i32,
}
impl table29_other_operator_shapes_Weight {
    pub unsafe fn operator_lt(
        this: *const Self,
        mut other: table29_other_operator_shapes_Weight,
    ) -> bool {
        return (((*this).grams) < (other.grams));
    }
}
operators!(
    table29_other_operator_shapes_Weight,
    is_less = |__lhs, __rhs| {
        table29_other_operator_shapes_Weight::operator_lt(&raw const (*__lhs), (*__rhs))
    },
);
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_other_operator_shapes_Height {
    pub millimeters: i32,
}
operators!(
    table29_other_operator_shapes_Height,
    is_less = |__lhs, __rhs| {
        ({
            let _lhs: *const table29_other_operator_shapes_Height = __lhs;
            operator_lt_4(_lhs, __rhs)
        })
    },
);
pub unsafe fn operator_lt_4(
    lhs: *const table29_other_operator_shapes_Height,
    rhs: *const table29_other_operator_shapes_Height,
) -> bool {
    return (((*lhs).millimeters) < ((*rhs).millimeters));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_other_operator_shapes_Depth {
    pub millimeters: i32,
}
impl table29_other_operator_shapes_Depth {
    pub unsafe fn operator_cmp(
        this: *const Self,
        other: *const table29_other_operator_shapes_Depth,
    ) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).millimeters),
            &((*other).millimeters),
        ));
    }
}
operators!(
    table29_other_operator_shapes_Depth,
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(table29_other_operator_shapes_Depth::operator_cmp(
            &raw const (*__lhs),
            __rhs,
        ))
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(table29_other_operator_shapes_Depth::operator_cmp(
            &raw const (*__lhs),
            __rhs,
        ))
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(table29_other_operator_shapes_Depth::operator_cmp(
            &raw const (*__lhs),
            __rhs,
        ))
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(table29_other_operator_shapes_Depth::operator_cmp(
            &raw const (*__lhs),
            __rhs,
        ))
    },
);
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_other_operator_shapes_Length {
    pub meters: i32,
}
impl table29_other_operator_shapes_Length {
    pub unsafe fn operator_cmp(
        this: *const Self,
        _a0: *const table29_other_operator_shapes_Length,
    ) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering = libcc2rs::StrongOrdering::from(
                std::cmp::Ord::cmp(&((*this).meters), &((*_a0).meters)),
            );
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return (libcc2rs::STRONG_ORDERING_EQUAL);
    }
    pub unsafe fn operator_eq(
        this: *const Self,
        _a0: *const table29_other_operator_shapes_Length,
    ) -> bool {
        return (((*this).meters) == ((*_a0).meters));
    }
}
operators!(
    table29_other_operator_shapes_Length,
    is_equal = |__lhs, __rhs| {
        table29_other_operator_shapes_Length::operator_eq(&raw const (*__lhs), __rhs)
    },
    is_not_equal = |__lhs, __rhs| {
        !(table29_other_operator_shapes_Length::operator_eq(&raw const (*__lhs), __rhs))
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(table29_other_operator_shapes_Length::operator_cmp(
            &raw const (*__lhs),
            __rhs,
        ))
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(table29_other_operator_shapes_Length::operator_cmp(
            &raw const (*__lhs),
            __rhs,
        ))
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(table29_other_operator_shapes_Length::operator_cmp(
            &raw const (*__lhs),
            __rhs,
        ))
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(table29_other_operator_shapes_Length::operator_cmp(
            &raw const (*__lhs),
            __rhs,
        ))
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        table29_other_operator_shapes_Length::operator_cmp(&raw const (*__lhs), __rhs)
    },
);
pub unsafe fn test_5() {
    {
        temporary!(__tmp_52: table29_other_operator_shapes_Weight );
        temporary!(__tmp_53: table29_other_operator_shapes_Weight );
        assert!(
            (({
                temporary!(__tmp_52 = table29_other_operator_shapes_Weight { grams: 3 });
                temporary!(__tmp_53 = table29_other_operator_shapes_Weight { grams: 5 });
                (*{
                    let __a: *const _ = (&mut __tmp_52);
                    let __b: *const _ = (&mut __tmp_53);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .grams
            }) == (5))
        )
    };
    {
        temporary!(__tmp_54: table29_other_operator_shapes_Height );
        temporary!(__tmp_55: table29_other_operator_shapes_Height );
        assert!(
            (({
                temporary!(__tmp_54 = table29_other_operator_shapes_Height { millimeters: 30 });
                temporary!(__tmp_55 = table29_other_operator_shapes_Height { millimeters: 50 });
                (*{
                    let __a: *const _ = (&mut __tmp_54);
                    let __b: *const _ = (&mut __tmp_55);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .millimeters
            }) == (30))
        )
    };
    {
        temporary!(__tmp_56: table29_other_operator_shapes_Depth );
        temporary!(__tmp_57: table29_other_operator_shapes_Depth );
        assert!(
            (({
                temporary!(__tmp_56 = table29_other_operator_shapes_Depth { millimeters: 7 });
                temporary!(__tmp_57 = table29_other_operator_shapes_Depth { millimeters: 4 });
                (*{
                    let __a: *const _ = (&mut __tmp_56);
                    let __b: *const _ = (&mut __tmp_57);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .millimeters
            }) == (7))
        )
    };
    {
        temporary!(__tmp_58: table29_other_operator_shapes_Length );
        temporary!(__tmp_59: table29_other_operator_shapes_Length );
        assert!(
            (({
                temporary!(__tmp_58 = table29_other_operator_shapes_Length { meters: 2 });
                temporary!(__tmp_59 = table29_other_operator_shapes_Length { meters: 9 });
                (*{
                    let __a: *const _ = (&mut __tmp_58);
                    let __b: *const _ = (&mut __tmp_59);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .meters
            }) == (2))
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_result_convertible_to_bool_Truth {
    pub value: bool,
}
impl table29_result_convertible_to_bool_Truth {
    pub unsafe fn to_bool(this: *const Self) -> bool {
        return (*this).value;
    }
}
operators!(
    table29_result_convertible_to_bool_Truth,
    is_equal = |__lhs, __rhs| {
        ((table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) as i32)
            == (table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) as i32))
    },
    is_not_equal = |__lhs, __rhs| {
        ((table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) as i32)
            != (table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) as i32))
    },
    is_less = |__lhs, __rhs| {
        ((table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) as i32)
            < (table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) as i32))
    },
    is_greater = |__lhs, __rhs| {
        ((table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) as i32)
            > (table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) as i32))
    },
    is_less_equal = |__lhs, __rhs| {
        ((table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) as i32)
            <= (table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) as i32))
    },
    is_greater_equal = |__lhs, __rhs| {
        ((table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) as i32)
            >= (table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) as i32))
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__lhs)) as i32),
            &(table29_result_convertible_to_bool_Truth::to_bool(&raw const (*__rhs)) as i32),
        ))
    },
);
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct table29_result_convertible_to_bool_Priority {
    pub level: i32,
}
impl table29_result_convertible_to_bool_Priority {
    pub unsafe fn operator_lt(
        this: *const Self,
        other: *const table29_result_convertible_to_bool_Priority,
    ) -> table29_result_convertible_to_bool_Truth {
        return table29_result_convertible_to_bool_Truth {
            value: (((*this).level) < ((*other).level)),
        };
    }
}
operators!(
    table29_result_convertible_to_bool_Priority,
    less = |__return, __lhs, __rhs| -> table29_result_convertible_to_bool_Truth {
        __return.write(table29_result_convertible_to_bool_Priority::operator_lt(
            &raw const (*__lhs),
            __rhs,
        ));
    },
    is_less = |__lhs, __rhs| {
        {
            temporary!(__tmp_60: table29_result_convertible_to_bool_Truth );
            table29_result_convertible_to_bool_Truth::to_bool(
                &(*{
                    temporary!(
                        __tmp_60 = table29_result_convertible_to_bool_Priority::operator_lt(
                            &raw const (*__lhs),
                            __rhs,
                        )
                    );
                    &mut __tmp_60
                }),
            )
        }
    },
);
pub unsafe fn test_6() {
    {
        temporary!(__tmp_61: table29_result_convertible_to_bool_Priority );
        temporary!(__tmp_62: table29_result_convertible_to_bool_Priority );
        assert!(
            (({
                temporary!(__tmp_61 = table29_result_convertible_to_bool_Priority { level: 2 });
                temporary!(__tmp_62 = table29_result_convertible_to_bool_Priority { level: 6 });
                (*{
                    let __a: *const _ = (&mut __tmp_61);
                    let __b: *const _ = (&mut __tmp_62);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .level
            }) == (6))
        )
    };
    {
        temporary!(__tmp_63: table29_result_convertible_to_bool_Priority );
        temporary!(__tmp_64: table29_result_convertible_to_bool_Priority );
        assert!(
            (({
                temporary!(__tmp_63 = table29_result_convertible_to_bool_Priority { level: 2 });
                temporary!(__tmp_64 = table29_result_convertible_to_bool_Priority { level: 6 });
                (*{
                    let __a: *const _ = (&mut __tmp_63);
                    let __b: *const _ = (&mut __tmp_64);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .level
            }) == (2))
        )
    };
    object!(
        priorities,
        CxxVector<table29_result_convertible_to_bool_Priority>,
        |priorities| {
            temporary!(__tmp_66: [ table29_result_convertible_to_bool_Priority ; 3] );
            temporary!(__tmp_65: CxxInitializerList<table29_result_convertible_to_bool_Priority> );
            Constructor::constructor(
                (priorities),
                (({
                    temporary!(
                        __tmp_65 = CxxInitializerList::new(
                            ({
                                temporary!(
                                    __tmp_66 = [
                                        table29_result_convertible_to_bool_Priority { level: 5 },
                                        table29_result_convertible_to_bool_Priority { level: 1 },
                                        table29_result_convertible_to_bool_Priority { level: 3 },
                                    ]
                                );
                                &mut __tmp_66
                            }
                                as *const table29_result_convertible_to_bool_Priority),
                            3
                        )
                    );
                    &mut __tmp_65
                })
                .bind_parameter_object(),),
            )
        }
    );
    {
        let mut __tmp_67 = { CxxVector::begin((&mut priorities).bind_lvalue()) };
        let mut __n: isize = 0;
        Subtraction::subtraction(
            &raw mut __n,
            (&CxxVector::end((&mut priorities).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_67).bind_lvalue_const(),
        );
        let __at = |__i: isize| -> *mut table29_result_convertible_to_bool_Priority {
            Subscripting::subscripting((&__tmp_67).bind_lvalue_const(), (&__i).bind_lvalue_const())
                .as_ptr()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x) as *const table29_result_convertible_to_bool_Priority;
            let __b = __at(__y) as *const table29_result_convertible_to_bool_Priority;
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                std::cmp::Ordering::Less
            } else if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
            {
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
    };
    assert!((((*CxxVector::element((&mut priorities).bind_lvalue(), 0_usize)).level) == (1)));
    assert!((((*CxxVector::element((&mut priorities).bind_lvalue(), 1_usize)).level) == (3)));
    assert!((((*CxxVector::element((&mut priorities).bind_lvalue(), 2_usize)).level) == (5)));
    {
        temporary!(__tmp_68: RandomAccessIterator<table29_result_convertible_to_bool_Priority> );
        assert!(
            (((*Indirection::indirection(
                ({
                    temporary!(
                        __tmp_68 = {
                            let mut __tmp_69 =
                                { CxxVector::begin((&mut priorities).bind_lvalue()) };
                            let mut __tmp_70 = { CxxVector::end((&mut priorities).bind_lvalue()) };
                            let mut __best = copy_constructed(&raw const __tmp_69);
                            if NotEqualComparable::is_not_equal(
                                (&__tmp_69).bind_lvalue_const(),
                                (&__tmp_70).bind_lvalue_const(),
                            ) {
                                let mut __it = (__tmp_69).clone();
                                PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    (&__it).bind_lvalue_const(),
                                    (&__tmp_70).bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection((&__best).bind_lvalue_const())
                                            .as_ptr()
                                            .bind_lvalue_const(),
                                        Indirection::indirection((&__it).bind_lvalue_const())
                                            .as_ptr()
                                            .bind_lvalue_const(),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            &raw mut __best,
                                            (&raw const __it).bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __it).bind_lvalue(),
                                    );
                                }
                            }
                            __best
                        }
                    );
                    &mut __tmp_68
                })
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct pairs_spec_p3_members_order_pairs_Rank {
    pub value: i32,
}
impl pairs_spec_p3_members_order_pairs_Rank {
    pub unsafe fn operator_lt(
        this: *const Self,
        other: *const pairs_spec_p3_members_order_pairs_Rank,
    ) -> bool {
        return (((*this).value) < ((*other).value));
    }
}
operators!(
    pairs_spec_p3_members_order_pairs_Rank,
    is_less = |__lhs, __rhs| {
        pairs_spec_p3_members_order_pairs_Rank::operator_lt(&raw const (*__lhs), __rhs)
    },
);
pub unsafe fn test_7() {
    let mut low: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 1 }), 9);
    let mut high: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 2 }), 0);
    let mut high_later: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 2 }), 5);
    assert!(LessThanComparable::is_less(
        (&mut low).bind_lvalue_const(),
        (&mut high).bind_lvalue_const()
    ));
    assert!(LessThanComparable::is_less(
        (&mut high).bind_lvalue_const(),
        (&mut high_later).bind_lvalue_const()
    ));
    assert!(LessThanComparable::is_less(
        (&mut low).bind_lvalue_const(),
        (&mut high_later).bind_lvalue_const()
    ));
    assert!(!LessThanComparable::is_less(
        (&mut high).bind_lvalue_const(),
        (&mut low).bind_lvalue_const()
    ));
    assert!(!LessThanComparable::is_less(
        (&mut high_later).bind_lvalue_const(),
        (&mut high).bind_lvalue_const()
    ));
    assert!(
        !(LessThanComparable::is_less(
            (&mut high).bind_lvalue_const(),
            (&mut low).bind_lvalue_const()
        ))
    );
    assert!(
        (((*{
            let __a: *const _ = &mut low;
            let __b: *const _ = &mut high;
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        })
        .1) == (0))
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const less_calls_2);
}
