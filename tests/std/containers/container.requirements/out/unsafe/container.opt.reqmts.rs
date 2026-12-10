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
    object!(a, (CxxVector<i32>), |a| Constructor::constructor(
        (a),
        ((&mut { CxxInitializerList::new([1, 2,]) }).bind_parameter_object(),)
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::constructor(
        (b),
        ((&mut { CxxInitializerList::new([1, 3,]) }).bind_parameter_object(),)
    ));
    object!(c, (CxxVector<i32>), |c| Constructor::constructor(
        (c),
        ((&mut { CxxInitializerList::new([1, 2, 0,]) }).bind_parameter_object(),)
    ));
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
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
    object!(a, (CxxVector<p4_less_than_comparable_elements_Key>), |a| {
        Constructor::constructor(
            (a),
            ((&mut {
                CxxInitializerList::new([
                    p4_less_than_comparable_elements_Key { v: 1 },
                    p4_less_than_comparable_elements_Key { v: 2 },
                ])
            })
                .bind_parameter_object(),),
        )
    });
    object!(b, (CxxVector<p4_less_than_comparable_elements_Key>), |b| {
        Constructor::constructor(
            (b),
            ((&mut {
                CxxInitializerList::new([
                    p4_less_than_comparable_elements_Key { v: 1 },
                    p4_less_than_comparable_elements_Key { v: 3 },
                ])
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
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
    object!(a, (CxxVector<p4_user_three_way_elements_Version>), |a| {
        Constructor::constructor(
            (a),
            ((&mut {
                CxxInitializerList::new([
                    p4_user_three_way_elements_Version { major: 1 },
                    p4_user_three_way_elements_Version { major: 2 },
                ])
            })
                .bind_parameter_object(),),
        )
    });
    object!(b, (CxxVector<p4_user_three_way_elements_Version>), |b| {
        Constructor::constructor(
            (b),
            ((&mut {
                CxxInitializerList::new([
                    p4_user_three_way_elements_Version { major: 1 },
                    p4_user_three_way_elements_Version { major: 3 },
                ])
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
    object!(a, (CxxVector<f64>), |a| Constructor::constructor(
        (a),
        (
            (&mut { CxxInitializerList::new([((f32::NAN) as f64), 1_f64,]) })
                .bind_parameter_object(),
        )
    ));
    object!(b, (CxxVector<f64>), |b| Constructor::constructor(
        (b),
        (
            (&mut { CxxInitializerList::new([((f32::NAN) as f64), 2_f64,]) })
                .bind_parameter_object(),
        )
    ));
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
    object!(
        a,
        (CxxVector<CxxVector<i32>>),
        |a| Constructor::constructor(
            (a),
            ((&mut {
                CxxInitializerList::new({
                    let mut __v: [CxxVector<i32>; 2] = ZeroInitialization::zero_init();
                    {
                        Constructor::constructor(
                            (&raw mut (*&raw mut __v)[0]),
                            ((&mut { CxxInitializerList::new([1]) }).bind_parameter_object(),),
                        );
                        Constructor::constructor(
                            (&raw mut (*&raw mut __v)[1]),
                            ((&mut { CxxInitializerList::new([2]) }).bind_parameter_object(),),
                        );
                    };
                    __v
                })
            })
                .bind_parameter_object(),)
        )
    );
    object!(
        b,
        (CxxVector<CxxVector<i32>>),
        |b| Constructor::constructor(
            (b),
            ((&mut {
                CxxInitializerList::new({
                    let mut __v: [CxxVector<i32>; 2] = ZeroInitialization::zero_init();
                    {
                        Constructor::constructor(
                            (&raw mut (*&raw mut __v)[0]),
                            ((&mut { CxxInitializerList::new([1]) }).bind_parameter_object(),),
                        );
                        Constructor::constructor(
                            (&raw mut (*&raw mut __v)[1]),
                            ((&mut { CxxInitializerList::new([2, 0]) }).bind_parameter_object(),),
                        );
                    };
                    __v
                })
            })
                .bind_parameter_object(),)
        )
    );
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
