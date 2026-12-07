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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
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
    let mut tickets: UnsafeCxxVector<table28_equal_operator_Ticket> = {
        let mut __v: UnsafeCxxVector<
            table28_equal_operator_Ticket,
            UnsafeCxxStdAllocator<table28_equal_operator_Ticket>,
        > = ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            ((&mut {
                UnsafeCxxInitializerList::new([
                    table28_equal_operator_Ticket { number: 4 },
                    table28_equal_operator_Ticket { number: 4 },
                    table28_equal_operator_Ticket { number: 7 },
                    table28_equal_operator_Ticket { number: 9 },
                    table28_equal_operator_Ticket { number: 9 },
                ])
            })
                .bind_parameter_object(),),
        );
        __v
    };
    assert!(
        (((*Indirection::indirection(
            (&mut {
                {
                    let mut __tmp_0 = { UnsafeCxxVector::begin((&mut tickets).bind_lvalue()) };
                    let mut __tmp_1 = { UnsafeCxxVector::end((&mut tickets).bind_lvalue()) };
                    let mut __it = (__tmp_0).clone();
                    while NotEqualComparable::is_not_equal(
                        (&__it).bind_lvalue_const(),
                        (&__tmp_1).bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection((&__it).bind_lvalue_const())
                            .as_ptr()
                            .bind_lvalue_const(),
                        (&(table28_equal_operator_Ticket { number: 7 })).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                    }
                    __it
                }
            })
                .bind_lvalue_const()
        )
        .as_ptr())
        .number)
            == (7))
    );
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_3 = { UnsafeCxxVector::begin((&mut tickets).bind_lvalue()) };
                let mut __tmp_4 = { UnsafeCxxVector::end((&mut tickets).bind_lvalue()) };
                let mut __it = (__tmp_3).clone();
                while NotEqualComparable::is_not_equal(
                    (&__it).bind_lvalue_const(),
                    (&__tmp_4).bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection((&__it).bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    (&(table28_equal_operator_Ticket { number: 5 })).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                }
                __it
            }
        })
            .bind_lvalue_const(),
        (&mut { UnsafeCxxVector::end((&mut tickets).bind_lvalue()) }).bind_lvalue_const()
    ));
    let mut last: UnsafeRandomAccessIterator<table28_equal_operator_Ticket> = {
        let mut __tmp_6 = { UnsafeCxxVector::begin((&mut tickets).bind_lvalue()) };
        let mut __tmp_7 = { UnsafeCxxVector::end((&mut tickets).bind_lvalue()) };
        if Cpp17EqualityComparable::is_equal(
            (&__tmp_6).bind_lvalue_const(),
            (&__tmp_7).bind_lvalue_const(),
        ) {
            (__tmp_7).clone()
        } else {
            let mut __write = __tmp_6.clone();
            let mut __it = (__tmp_6).clone();
            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
            while NotEqualComparable::is_not_equal(
                (&__it).bind_lvalue_const(),
                (&__tmp_7).bind_lvalue_const(),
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
        ((((*UnsafeCxxVector::element((&mut tickets).bind_lvalue(), 0_usize)).number) == (4))
            && (((*UnsafeCxxVector::element((&mut tickets).bind_lvalue(), 1_usize)).number)
                == (7)))
            && (((*UnsafeCxxVector::element((&mut tickets).bind_lvalue(), 2_usize)).number) == (9))
    );
    PrefixIncrement::prefix_increment((&mut last).bind_lvalue()).as_ptr();
    assert!(NotEqualComparable::is_not_equal(
        (&mut last).bind_lvalue_const(),
        (&mut { UnsafeCxxVector::end((&mut tickets).bind_lvalue()) }).bind_lvalue_const()
    ));
    PrefixIncrement::prefix_increment((&mut last).bind_lvalue()).as_ptr();
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut last).bind_lvalue_const(),
        (&mut { UnsafeCxxVector::end((&mut tickets).bind_lvalue()) }).bind_lvalue_const()
    ));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
#[conversion_function(to_bool, LvalueRef<Const<table28_result_convertible_to_bool_Truth >>, bool )]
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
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
        table28_result_convertible_to_bool_Truth::to_bool(
            &table28_result_convertible_to_bool_Ticket::operator_eq(&raw const (*__lhs), __rhs),
        )
    },
);
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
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
        table28_result_convertible_to_bool_Truth::to_bool(
            &table28_result_convertible_to_bool_Badge::operator_eq(&raw const (*__lhs), __rhs),
        )
    },
);
pub unsafe fn test_1() {
    let mut tickets: UnsafeCxxVector<table28_result_convertible_to_bool_Ticket> = {
        let mut __v: UnsafeCxxVector<
            table28_result_convertible_to_bool_Ticket,
            UnsafeCxxStdAllocator<table28_result_convertible_to_bool_Ticket>,
        > = ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            ((&mut {
                UnsafeCxxInitializerList::new([
                    table28_result_convertible_to_bool_Ticket { number: 4 },
                    table28_result_convertible_to_bool_Ticket { number: 7 },
                    table28_result_convertible_to_bool_Ticket { number: 9 },
                ])
            })
                .bind_parameter_object(),),
        );
        __v
    };
    assert!(
        (((*Indirection::indirection(
            (&mut {
                {
                    let mut __tmp_9 = { UnsafeCxxVector::begin((&mut tickets).bind_lvalue()) };
                    let mut __tmp_10 = { UnsafeCxxVector::end((&mut tickets).bind_lvalue()) };
                    let mut __it = (__tmp_9).clone();
                    while NotEqualComparable::is_not_equal(
                        (&__it).bind_lvalue_const(),
                        (&__tmp_10).bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection((&__it).bind_lvalue_const())
                            .as_ptr()
                            .bind_lvalue_const(),
                        (&(table28_result_convertible_to_bool_Ticket { number: 9 }))
                            .bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                    }
                    __it
                }
            })
                .bind_lvalue_const()
        )
        .as_ptr())
        .number)
            == (9))
    );
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_12 = { UnsafeCxxVector::begin((&mut tickets).bind_lvalue()) };
                let mut __tmp_13 = { UnsafeCxxVector::end((&mut tickets).bind_lvalue()) };
                let mut __it = (__tmp_12).clone();
                while NotEqualComparable::is_not_equal(
                    (&__it).bind_lvalue_const(),
                    (&__tmp_13).bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection((&__it).bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    (&(table28_result_convertible_to_bool_Ticket { number: 5 }))
                        .bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                }
                __it
            }
        })
            .bind_lvalue_const(),
        (&mut { UnsafeCxxVector::end((&mut tickets).bind_lvalue()) }).bind_lvalue_const()
    ));
    let mut badges: UnsafeCxxVector<table28_result_convertible_to_bool_Badge> = {
        let mut __v: UnsafeCxxVector<
            table28_result_convertible_to_bool_Badge,
            UnsafeCxxStdAllocator<table28_result_convertible_to_bool_Badge>,
        > = ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            ((&mut {
                UnsafeCxxInitializerList::new([
                    table28_result_convertible_to_bool_Badge { id: 1 },
                    table28_result_convertible_to_bool_Badge { id: 2 },
                    table28_result_convertible_to_bool_Badge { id: 3 },
                ])
            })
                .bind_parameter_object(),),
        );
        __v
    };
    assert!(
        (((*Indirection::indirection(
            (&mut {
                {
                    let mut __tmp_15 = { UnsafeCxxVector::begin((&mut badges).bind_lvalue()) };
                    let mut __tmp_16 = { UnsafeCxxVector::end((&mut badges).bind_lvalue()) };
                    let mut __it = (__tmp_15).clone();
                    while NotEqualComparable::is_not_equal(
                        (&__it).bind_lvalue_const(),
                        (&__tmp_16).bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection((&__it).bind_lvalue_const())
                            .as_ptr()
                            .bind_lvalue_const(),
                        (&2).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                    }
                    __it
                }
            })
                .bind_lvalue_const()
        )
        .as_ptr())
        .id) == (2))
    );
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_18 = { UnsafeCxxVector::begin((&mut badges).bind_lvalue()) };
                let mut __tmp_19 = { UnsafeCxxVector::end((&mut badges).bind_lvalue()) };
                let mut __it = (__tmp_18).clone();
                while NotEqualComparable::is_not_equal(
                    (&__it).bind_lvalue_const(),
                    (&__tmp_19).bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection((&__it).bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    (&8).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                }
                __it
            }
        })
            .bind_lvalue_const(),
        (&mut { UnsafeCxxVector::end((&mut badges).bind_lvalue()) }).bind_lvalue_const()
    ));
}
pub static mut less_calls_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct table29_member_operator_Version {
    pub major: i32,
    pub minor: i32,
}
impl table29_member_operator_Version {
    pub unsafe fn operator_lt(
        this: *const Self,
        other: *const table29_member_operator_Version,
    ) -> bool {
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_2))).bind_lvalue(),
        );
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
    let mut versions: UnsafeCxxVector<table29_member_operator_Version> = {
        let mut __v: UnsafeCxxVector<
            table29_member_operator_Version,
            UnsafeCxxStdAllocator<table29_member_operator_Version>,
        > = ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            ((&mut {
                UnsafeCxxInitializerList::new([
                    table29_member_operator_Version { major: 2, minor: 1 },
                    table29_member_operator_Version { major: 1, minor: 9 },
                    table29_member_operator_Version { major: 2, minor: 0 },
                ])
            })
                .bind_parameter_object(),),
        );
        __v
    };
    {
        let mut __tmp_21 = { UnsafeCxxVector::begin((&mut versions).bind_lvalue()) };
        object!(__distance, isize, |__this| Subtraction::subtraction(
            __this,
            (&UnsafeCxxVector::end((&mut versions).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_21).bind_lvalue_const()
        ));
        let __n: isize = move_constructed(&raw mut __distance);
        let __at = |__i: isize| -> *mut table29_member_operator_Version {
            Subscripting::subscripting((&__tmp_21).bind_lvalue_const(), (&__i).bind_lvalue_const())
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
        (((*UnsafeCxxVector::element((&mut versions).bind_lvalue(), 0_usize)).major) == (1))
            && (((*UnsafeCxxVector::element((&mut versions).bind_lvalue(), 0_usize)).minor) == (9))
    );
    assert!(
        (((*UnsafeCxxVector::element((&mut versions).bind_lvalue(), 1_usize)).major) == (2))
            && (((*UnsafeCxxVector::element((&mut versions).bind_lvalue(), 1_usize)).minor) == (0))
    );
    assert!(
        (((*UnsafeCxxVector::element((&mut versions).bind_lvalue(), 2_usize)).major) == (2))
            && (((*UnsafeCxxVector::element((&mut versions).bind_lvalue(), 2_usize)).minor) == (1))
    );
    assert!(
        (((*Indirection::indirection(
            (&mut {
                {
                    let mut __tmp_22 = { UnsafeCxxVector::begin((&mut versions).bind_lvalue()) };
                    let mut __tmp_23 = { UnsafeCxxVector::end((&mut versions).bind_lvalue()) };
                    let mut __best = __tmp_22.clone();
                    if NotEqualComparable::is_not_equal(
                        (&__tmp_22).bind_lvalue_const(),
                        (&__tmp_23).bind_lvalue_const(),
                    ) {
                        let mut __it = (__tmp_22).clone();
                        PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                        while NotEqualComparable::is_not_equal(
                            (&__it).bind_lvalue_const(),
                            (&__tmp_23).bind_lvalue_const(),
                        ) {
                            if LessThanComparable::is_less(
                                Indirection::indirection((&__best).bind_lvalue_const())
                                    .as_ptr()
                                    .bind_lvalue_const(),
                                Indirection::indirection((&__it).bind_lvalue_const())
                                    .as_ptr()
                                    .bind_lvalue_const(),
                            ) {
                                __best = __it.clone();
                            }
                            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                        }
                    }
                    __best
                }
            })
                .bind_lvalue_const()
        )
        .as_ptr())
        .minor)
            == (1))
    );
    let mut downloads: UnsafeMap<
        table29_member_operator_Version,
        (table29_member_operator_Version, i32),
    > = UnsafeMap::new();
    (*downloads.subscript(&new_version, || 0_i32)) = 7;
    (*downloads.subscript(&old_version, || 0_i32)) = 3;
    (*downloads.subscript(&new_version, || 0_i32)) += 1;
    assert!(((downloads.len()) == (2_usize)));
    assert!(
        (((*Indirection::indirection((&mut { downloads.begin() }).bind_lvalue_const()).as_ptr())
            .1)
            == (3))
    );
    assert!(((*downloads.subscript(&new_version, || 0_i32)) == (8)));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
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
    assert!(
        (({
            let mut __tmp_24: table29_other_operator_shapes_Weight =
                table29_other_operator_shapes_Weight { grams: 3 };
            let mut __tmp_25: table29_other_operator_shapes_Weight =
                table29_other_operator_shapes_Weight { grams: 5 };
            (*{
                let __a: *const _ = (&mut __tmp_24);
                let __b: *const _ = (&mut __tmp_25);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
            .grams
        }) == (5))
    );
    assert!(
        (({
            let mut __tmp_26: table29_other_operator_shapes_Height =
                table29_other_operator_shapes_Height { millimeters: 30 };
            let mut __tmp_27: table29_other_operator_shapes_Height =
                table29_other_operator_shapes_Height { millimeters: 50 };
            (*{
                let __a: *const _ = (&mut __tmp_26);
                let __b: *const _ = (&mut __tmp_27);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
            .millimeters
        }) == (30))
    );
    assert!(
        (({
            let mut __tmp_28: table29_other_operator_shapes_Depth =
                table29_other_operator_shapes_Depth { millimeters: 7 };
            let mut __tmp_29: table29_other_operator_shapes_Depth =
                table29_other_operator_shapes_Depth { millimeters: 4 };
            (*{
                let __a: *const _ = (&mut __tmp_28);
                let __b: *const _ = (&mut __tmp_29);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
            .millimeters
        }) == (7))
    );
    assert!(
        (({
            let mut __tmp_30: table29_other_operator_shapes_Length =
                table29_other_operator_shapes_Length { meters: 2 };
            let mut __tmp_31: table29_other_operator_shapes_Length =
                table29_other_operator_shapes_Length { meters: 9 };
            (*{
                let __a: *const _ = (&mut __tmp_30);
                let __b: *const _ = (&mut __tmp_31);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
            .meters
        }) == (2))
    );
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
#[conversion_function(to_bool, LvalueRef<Const<table29_result_convertible_to_bool_Truth >>, bool )]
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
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
        table29_result_convertible_to_bool_Truth::to_bool(
            &table29_result_convertible_to_bool_Priority::operator_lt(&raw const (*__lhs), __rhs),
        )
    },
);
pub unsafe fn test_6() {
    assert!(
        (({
            let mut __tmp_32: table29_result_convertible_to_bool_Priority =
                table29_result_convertible_to_bool_Priority { level: 2 };
            let mut __tmp_33: table29_result_convertible_to_bool_Priority =
                table29_result_convertible_to_bool_Priority { level: 6 };
            (*{
                let __a: *const _ = (&mut __tmp_32);
                let __b: *const _ = (&mut __tmp_33);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
            .level
        }) == (6))
    );
    assert!(
        (({
            let mut __tmp_34: table29_result_convertible_to_bool_Priority =
                table29_result_convertible_to_bool_Priority { level: 2 };
            let mut __tmp_35: table29_result_convertible_to_bool_Priority =
                table29_result_convertible_to_bool_Priority { level: 6 };
            (*{
                let __a: *const _ = (&mut __tmp_34);
                let __b: *const _ = (&mut __tmp_35);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
            .level
        }) == (2))
    );
    let mut priorities: UnsafeCxxVector<table29_result_convertible_to_bool_Priority> = {
        let mut __v: UnsafeCxxVector<
            table29_result_convertible_to_bool_Priority,
            UnsafeCxxStdAllocator<table29_result_convertible_to_bool_Priority>,
        > = ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            ((&mut {
                UnsafeCxxInitializerList::new([
                    table29_result_convertible_to_bool_Priority { level: 5 },
                    table29_result_convertible_to_bool_Priority { level: 1 },
                    table29_result_convertible_to_bool_Priority { level: 3 },
                ])
            })
                .bind_parameter_object(),),
        );
        __v
    };
    {
        let mut __tmp_36 = { UnsafeCxxVector::begin((&mut priorities).bind_lvalue()) };
        object!(__distance, isize, |__this| Subtraction::subtraction(
            __this,
            (&UnsafeCxxVector::end((&mut priorities).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_36).bind_lvalue_const()
        ));
        let __n: isize = move_constructed(&raw mut __distance);
        let __at = |__i: isize| -> *mut table29_result_convertible_to_bool_Priority {
            Subscripting::subscripting((&__tmp_36).bind_lvalue_const(), (&__i).bind_lvalue_const())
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
    assert!((((*UnsafeCxxVector::element((&mut priorities).bind_lvalue(), 0_usize)).level) == (1)));
    assert!((((*UnsafeCxxVector::element((&mut priorities).bind_lvalue(), 1_usize)).level) == (3)));
    assert!((((*UnsafeCxxVector::element((&mut priorities).bind_lvalue(), 2_usize)).level) == (5)));
    assert!(
        (((*Indirection::indirection(
            (&mut {
                {
                    let mut __tmp_37 = { UnsafeCxxVector::begin((&mut priorities).bind_lvalue()) };
                    let mut __tmp_38 = { UnsafeCxxVector::end((&mut priorities).bind_lvalue()) };
                    let mut __best = __tmp_37.clone();
                    if NotEqualComparable::is_not_equal(
                        (&__tmp_37).bind_lvalue_const(),
                        (&__tmp_38).bind_lvalue_const(),
                    ) {
                        let mut __it = (__tmp_37).clone();
                        PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                        while NotEqualComparable::is_not_equal(
                            (&__it).bind_lvalue_const(),
                            (&__tmp_38).bind_lvalue_const(),
                        ) {
                            if LessThanComparable::is_less(
                                Indirection::indirection((&__best).bind_lvalue_const())
                                    .as_ptr()
                                    .bind_lvalue_const(),
                                Indirection::indirection((&__it).bind_lvalue_const())
                                    .as_ptr()
                                    .bind_lvalue_const(),
                            ) {
                                __best = __it.clone();
                            }
                            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                        }
                    }
                    __best
                }
            })
                .bind_lvalue_const()
        )
        .as_ptr())
        .level)
            == (5))
    );
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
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
