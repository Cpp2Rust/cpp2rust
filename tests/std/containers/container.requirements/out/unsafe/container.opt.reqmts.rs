#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    object!(a, CxxVector<i32>, |a| {
        temporary!(__tmp_1: [ i32 ; 2] );
        temporary!(__tmp_0: CxxInitializerList<i32> );
        Constructor::constructor(
            (a),
            (({
                temporary!(
                    __tmp_0 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_1 = [1, 2,]);
                            &mut __tmp_1
                        } as *const i32),
                        2
                    )
                );
                &mut __tmp_0
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<i32>, |b| {
        temporary!(__tmp_3: [ i32 ; 2] );
        temporary!(__tmp_2: CxxInitializerList<i32> );
        Constructor::constructor(
            (b),
            (({
                temporary!(
                    __tmp_2 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_3 = [1, 3,]);
                            &mut __tmp_3
                        } as *const i32),
                        2
                    )
                );
                &mut __tmp_2
            })
            .bind_parameter_object(),),
        )
    });
    object!(c, CxxVector<i32>, |c| {
        temporary!(__tmp_5: [ i32 ; 3] );
        temporary!(__tmp_4: CxxInitializerList<i32> );
        Constructor::constructor(
            (c),
            (({
                temporary!(
                    __tmp_4 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_5 = [1, 2, 0,]);
                            &mut __tmp_5
                        } as *const i32),
                        3
                    )
                );
                &mut __tmp_4
            })
            .bind_parameter_object(),),
        )
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (&mut a).bind_lvalue_const(),
                (&mut b).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_LESS));
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (&mut b).bind_lvalue_const(),
                (&mut a).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_GREATER));
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (&mut a).bind_lvalue_const(),
                (&mut a).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_EQUAL));
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (&mut a).bind_lvalue_const(),
                (&mut c).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_LESS));
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_less_than_comparable_elements_Key {
    pub v: i32,
}
impl p4_less_than_comparable_elements_Key {
    pub unsafe fn operator_lt(
        this: *const Self,
        o: *const p4_less_than_comparable_elements_Key,
    ) -> bool {
        return (((*this).v) < ((*o).v));
    }
}
operators!(
    p4_less_than_comparable_elements_Key,
    is_less = |__lhs, __rhs| {
        p4_less_than_comparable_elements_Key::operator_lt(&raw const (*__lhs), __rhs)
    },
);
pub unsafe fn test_1() {
    object!(a, CxxVector<p4_less_than_comparable_elements_Key>, |a| {
        temporary!(__tmp_7: [ p4_less_than_comparable_elements_Key ; 2] );
        temporary!(__tmp_6: CxxInitializerList<p4_less_than_comparable_elements_Key> );
        Constructor::constructor(
            (a),
            (({
                temporary!(
                    __tmp_6 = CxxInitializerList::new(
                        ({
                            temporary!(
                                __tmp_7 = [
                                    p4_less_than_comparable_elements_Key { v: 1 },
                                    p4_less_than_comparable_elements_Key { v: 2 },
                                ]
                            );
                            &mut __tmp_7
                        } as *const p4_less_than_comparable_elements_Key),
                        2
                    )
                );
                &mut __tmp_6
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<p4_less_than_comparable_elements_Key>, |b| {
        temporary!(__tmp_9: [ p4_less_than_comparable_elements_Key ; 2] );
        temporary!(__tmp_8: CxxInitializerList<p4_less_than_comparable_elements_Key> );
        Constructor::constructor(
            (b),
            (({
                temporary!(
                    __tmp_8 = CxxInitializerList::new(
                        ({
                            temporary!(
                                __tmp_9 = [
                                    p4_less_than_comparable_elements_Key { v: 1 },
                                    p4_less_than_comparable_elements_Key { v: 3 },
                                ]
                            );
                            &mut __tmp_9
                        } as *const p4_less_than_comparable_elements_Key),
                        2
                    )
                );
                &mut __tmp_8
            })
            .bind_parameter_object(),),
        )
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (&mut a).bind_lvalue_const(),
                (&mut b).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from((libcc2rs::WEAK_ORDERING_LESS));
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (&mut b).bind_lvalue_const(),
                (&mut a).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from((libcc2rs::WEAK_ORDERING_GREATER));
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (&mut a).bind_lvalue_const(),
                (&mut a).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from((libcc2rs::WEAK_ORDERING_EQUIVALENT));
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!(
        (((is_lt(CxxVector::compare_three_way(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))) && (is_gt(CxxVector::compare_three_way(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )))) && (is_lteq(CxxVector::compare_three_way(
            (&mut a).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )))) && (is_gteq(CxxVector::compare_three_way(
            (&mut a).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_user_three_way_elements_Version {
    pub major: i32,
}
impl p4_user_three_way_elements_Version {
    pub unsafe fn operator_cmp(
        this: *const Self,
        o: *const p4_user_three_way_elements_Version,
    ) -> libcc2rs::StrongOrdering {
        if (((*this).major) < ((*o).major)) {
            return (libcc2rs::STRONG_ORDERING_LESS);
        }
        if (((*this).major) > ((*o).major)) {
            return (libcc2rs::STRONG_ORDERING_GREATER);
        }
        return (libcc2rs::STRONG_ORDERING_EQUAL);
    }
    pub unsafe fn operator_eq(
        this: *const Self,
        o: *const p4_user_three_way_elements_Version,
    ) -> bool {
        return (((*this).major) == ((*o).major));
    }
}
operators!(
    p4_user_three_way_elements_Version,
    is_equal = |__lhs, __rhs| {
        p4_user_three_way_elements_Version::operator_eq(&raw const (*__lhs), __rhs)
    },
    is_not_equal = |__lhs, __rhs| {
        !(p4_user_three_way_elements_Version::operator_eq(&raw const (*__lhs), __rhs))
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(p4_user_three_way_elements_Version::operator_cmp(
            &raw const (*__lhs),
            __rhs,
        ))
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(p4_user_three_way_elements_Version::operator_cmp(
            &raw const (*__lhs),
            __rhs,
        ))
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(p4_user_three_way_elements_Version::operator_cmp(
            &raw const (*__lhs),
            __rhs,
        ))
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(p4_user_three_way_elements_Version::operator_cmp(
            &raw const (*__lhs),
            __rhs,
        ))
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        p4_user_three_way_elements_Version::operator_cmp(&raw const (*__lhs), __rhs)
    },
);
pub unsafe fn test_2() {
    object!(a, CxxVector<p4_user_three_way_elements_Version>, |a| {
        temporary!(__tmp_11: [ p4_user_three_way_elements_Version ; 2] );
        temporary!(__tmp_10: CxxInitializerList<p4_user_three_way_elements_Version> );
        Constructor::constructor(
            (a),
            (({
                temporary!(
                    __tmp_10 = CxxInitializerList::new(
                        ({
                            temporary!(
                                __tmp_11 = [
                                    p4_user_three_way_elements_Version { major: 1 },
                                    p4_user_three_way_elements_Version { major: 2 },
                                ]
                            );
                            &mut __tmp_11
                        } as *const p4_user_three_way_elements_Version),
                        2
                    )
                );
                &mut __tmp_10
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<p4_user_three_way_elements_Version>, |b| {
        temporary!(__tmp_13: [ p4_user_three_way_elements_Version ; 2] );
        temporary!(__tmp_12: CxxInitializerList<p4_user_three_way_elements_Version> );
        Constructor::constructor(
            (b),
            (({
                temporary!(
                    __tmp_12 = CxxInitializerList::new(
                        ({
                            temporary!(
                                __tmp_13 = [
                                    p4_user_three_way_elements_Version { major: 1 },
                                    p4_user_three_way_elements_Version { major: 3 },
                                ]
                            );
                            &mut __tmp_13
                        } as *const p4_user_three_way_elements_Version),
                        2
                    )
                );
                &mut __tmp_12
            })
            .bind_parameter_object(),),
        )
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (&mut a).bind_lvalue_const(),
                (&mut b).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_LESS));
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!(
        ((!Cpp17EqualityComparable::is_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )) && (is_lt(CxxVector::compare_three_way(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )))) && (is_gt(CxxVector::compare_three_way(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )))
    );
}
pub unsafe fn test_3() {
    object!(a, CxxVector<f64>, |a| {
        temporary!(__tmp_15: [ f64 ; 2] );
        temporary!(__tmp_14: CxxInitializerList<f64> );
        Constructor::constructor(
            (a),
            (({
                temporary!(
                    __tmp_14 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_15 = [((f32::NAN) as f64), 1_f64,]);
                            &mut __tmp_15
                        } as *const f64),
                        2
                    )
                );
                &mut __tmp_14
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<f64>, |b| {
        temporary!(__tmp_17: [ f64 ; 2] );
        temporary!(__tmp_16: CxxInitializerList<f64> );
        Constructor::constructor(
            (b),
            (({
                temporary!(
                    __tmp_16 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_17 = [((f32::NAN) as f64), 2_f64,]);
                            &mut __tmp_17
                        } as *const f64),
                        2
                    )
                );
                &mut __tmp_16
            })
            .bind_parameter_object(),),
        )
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (&mut a).bind_lvalue_const(),
                (&mut b).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from((libcc2rs::PARTIAL_ORDERING_UNORDERED));
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!(
        (((!(is_lt(CxxVector::compare_three_way(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )))) && (!(is_gt(CxxVector::compare_three_way(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )))))
            && (!(is_lteq(CxxVector::compare_three_way(
                (&mut a).bind_lvalue_const(),
                (&mut b).bind_lvalue_const()
            )))))
            && (!(is_gteq(CxxVector::compare_three_way(
                (&mut a).bind_lvalue_const(),
                (&mut b).bind_lvalue_const()
            ))))
    );
}
pub unsafe fn test_4() {
    object!(a, CxxVector<CxxVector<i32>>, |a| {
        temporary!(__tmp_21: [ i32 ; 1] );
        temporary!(__tmp_20: CxxInitializerList<i32> );
        temporary!(__tmp_23: [ i32 ; 1] );
        temporary!(__tmp_22: CxxInitializerList<i32> );
        temporary!(__tmp_19: [ CxxVector<i32> ; 2]  = ZeroInitialization::zero_init());
        temporary!(__tmp_18: CxxInitializerList<CxxVector<i32>> );
        Constructor::constructor(
            (a),
            (({
                temporary!(
                    __tmp_18 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_19, {
                                Constructor::constructor(
                                    (&raw mut (*&raw mut __tmp_19)[0]),
                                    (({
                                        temporary!(
                                            __tmp_20 = CxxInitializerList::new(
                                                ({
                                                    temporary!(__tmp_21 = [1,]);
                                                    &mut __tmp_21
                                                }
                                                    as *const i32),
                                                1
                                            )
                                        );
                                        &mut __tmp_20
                                    })
                                    .bind_parameter_object(),),
                                );
                                Constructor::constructor(
                                    (&raw mut (*&raw mut __tmp_19)[1]),
                                    (({
                                        temporary!(
                                            __tmp_22 = CxxInitializerList::new(
                                                ({
                                                    temporary!(__tmp_23 = [2,]);
                                                    &mut __tmp_23
                                                }
                                                    as *const i32),
                                                1
                                            )
                                        );
                                        &mut __tmp_22
                                    })
                                    .bind_parameter_object(),),
                                );
                            });
                            &mut __tmp_19
                        } as *const CxxVector<i32>),
                        2
                    )
                );
                &mut __tmp_18
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<CxxVector<i32>>, |b| {
        temporary!(__tmp_27: [ i32 ; 1] );
        temporary!(__tmp_26: CxxInitializerList<i32> );
        temporary!(__tmp_29: [ i32 ; 2] );
        temporary!(__tmp_28: CxxInitializerList<i32> );
        temporary!(__tmp_25: [ CxxVector<i32> ; 2]  = ZeroInitialization::zero_init());
        temporary!(__tmp_24: CxxInitializerList<CxxVector<i32>> );
        Constructor::constructor(
            (b),
            (({
                temporary!(
                    __tmp_24 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_25, {
                                Constructor::constructor(
                                    (&raw mut (*&raw mut __tmp_25)[0]),
                                    (({
                                        temporary!(
                                            __tmp_26 = CxxInitializerList::new(
                                                ({
                                                    temporary!(__tmp_27 = [1,]);
                                                    &mut __tmp_27
                                                }
                                                    as *const i32),
                                                1
                                            )
                                        );
                                        &mut __tmp_26
                                    })
                                    .bind_parameter_object(),),
                                );
                                Constructor::constructor(
                                    (&raw mut (*&raw mut __tmp_25)[1]),
                                    (({
                                        temporary!(
                                            __tmp_28 = CxxInitializerList::new(
                                                ({
                                                    temporary!(__tmp_29 = [2, 0,]);
                                                    &mut __tmp_29
                                                }
                                                    as *const i32),
                                                2
                                            )
                                        );
                                        &mut __tmp_28
                                    })
                                    .bind_parameter_object(),),
                                );
                            });
                            &mut __tmp_25
                        } as *const CxxVector<i32>),
                        2
                    )
                );
                &mut __tmp_24
            })
            .bind_parameter_object(),),
        )
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (&mut a).bind_lvalue_const(),
                (&mut b).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_LESS));
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!(
        (is_lt(CxxVector::compare_three_way(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))) && (!Cpp17EqualityComparable::is_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))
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
    test_2();
    test_3();
    test_4();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
