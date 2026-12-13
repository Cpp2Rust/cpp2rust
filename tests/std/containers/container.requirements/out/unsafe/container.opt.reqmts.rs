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
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::constructor(
        (b),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 3,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    object!(c, (CxxVector<i32>), |c| Constructor::constructor(
        (c),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 0,]) as *const i32), 3)))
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
pub unsafe fn test_1() {
    object!(a, (CxxVector<p4_less_than_comparable_elements_Key>), |a| {
        Constructor::constructor(
            (a),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    p4_less_than_comparable_elements_Key { v: 1 },
                    p4_less_than_comparable_elements_Key { v: 2 },
                ]) as *const p4_less_than_comparable_elements_Key),
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    object!(b, (CxxVector<p4_less_than_comparable_elements_Key>), |b| {
        Constructor::constructor(
            (b),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    p4_less_than_comparable_elements_Key { v: 1 },
                    p4_less_than_comparable_elements_Key { v: 3 },
                ]) as *const p4_less_than_comparable_elements_Key),
                2,
            )))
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
pub unsafe fn test_2() {
    object!(a, (CxxVector<p4_user_three_way_elements_Version>), |a| {
        Constructor::constructor(
            (a),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    p4_user_three_way_elements_Version { major: 1 },
                    p4_user_three_way_elements_Version { major: 2 },
                ]) as *const p4_user_three_way_elements_Version),
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    object!(b, (CxxVector<p4_user_three_way_elements_Version>), |b| {
        Constructor::constructor(
            (b),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    p4_user_three_way_elements_Version { major: 1 },
                    p4_user_three_way_elements_Version { major: 3 },
                ]) as *const p4_user_three_way_elements_Version),
                2,
            )))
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
            (&mut (CxxInitializerList::new(
                (&mut ([((f32::NAN) as f64), 1_f64,]) as *const f64),
                2
            )))
                .bind_parameter_object(),
        )
    ));
    object!(b, (CxxVector<f64>), |b| Constructor::constructor(
        (b),
        (
            (&mut (CxxInitializerList::new(
                (&mut ([((f32::NAN) as f64), 2_f64,]) as *const f64),
                2
            )))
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
    object!(a, (CxxVector<CxxVector<i32>>), |a| {
        temporary!(__tmp_0: [ CxxVector<i32> ; 2] = ZeroInitialization::zero_init());
        Constructor::constructor(
            (a),
            ((&mut (CxxInitializerList::new(
                (temporary!(__tmp_0, {
                    Constructor::constructor(
                        (&raw mut (*&raw mut __tmp_0)[0]),
                        (
                            (&mut (CxxInitializerList::new((&mut ([1]) as *const i32), 1)))
                                .bind_parameter_object(),
                        ),
                    );
                    Constructor::constructor(
                        (&raw mut (*&raw mut __tmp_0)[1]),
                        (
                            (&mut (CxxInitializerList::new((&mut ([2]) as *const i32), 1)))
                                .bind_parameter_object(),
                        ),
                    );
                }) as *const CxxVector<i32>),
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    object!(b, (CxxVector<CxxVector<i32>>), |b| {
        temporary!(__tmp_1: [ CxxVector<i32> ; 2] = ZeroInitialization::zero_init());
        Constructor::constructor(
            (b),
            ((&mut (CxxInitializerList::new(
                (temporary!(__tmp_1, {
                    Constructor::constructor(
                        (&raw mut (*&raw mut __tmp_1)[0]),
                        (
                            (&mut (CxxInitializerList::new((&mut ([1]) as *const i32), 1)))
                                .bind_parameter_object(),
                        ),
                    );
                    Constructor::constructor(
                        (&raw mut (*&raw mut __tmp_1)[1]),
                        (
                            (&mut (CxxInitializerList::new((&mut ([2, 0]) as *const i32), 2)))
                                .bind_parameter_object(),
                        ),
                    );
                }) as *const CxxVector<i32>),
                2,
            )))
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
impl
    Cpp17EqualityComparable<
        p4_user_three_way_elements_Version,
        LvalueRef<Const<p4_user_three_way_elements_Version>>,
        LvalueRef<Const<p4_user_three_way_elements_Version>>,
    > for p4_user_three_way_elements_Version
{
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut bool,
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) {
        let a = (a.as_ptr() as *const p4_user_three_way_elements_Version);
        let b = (b.as_ptr() as *const p4_user_three_way_elements_Version);
        __return.write(p4_user_three_way_elements_Version::operator_eq(
            &raw const (*a),
            b,
        ));
    }
    unsafe fn is_equal(
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) -> bool {
        let a = (a.as_ptr() as *const p4_user_three_way_elements_Version);
        let b = (b.as_ptr() as *const p4_user_three_way_elements_Version);
        {
            temporary!(__tmp_2: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_2 =
                            p4_user_three_way_elements_Version::operator_eq(&raw const (*a), b,)
                    );
                    <bool as ConvertibleTo<_>>::convert(&raw mut __v, RvalueRef::bind(&mut __tmp_2))
                });
                __v
            }
        }
    }
}
impl
    LessThanComparable<
        p4_less_than_comparable_elements_Key,
        LvalueRef<Const<p4_less_than_comparable_elements_Key>>,
        LvalueRef<Const<p4_less_than_comparable_elements_Key>>,
    > for p4_less_than_comparable_elements_Key
{
    type Result = bool;
    unsafe fn less(
        __return: *mut bool,
        a: LvalueRef<Const<p4_less_than_comparable_elements_Key>>,
        b: LvalueRef<Const<p4_less_than_comparable_elements_Key>>,
    ) {
        let a = (a.as_ptr() as *const p4_less_than_comparable_elements_Key);
        let b = (b.as_ptr() as *const p4_less_than_comparable_elements_Key);
        __return.write(p4_less_than_comparable_elements_Key::operator_lt(
            &raw const (*a),
            b,
        ));
    }
    unsafe fn is_less(
        a: LvalueRef<Const<p4_less_than_comparable_elements_Key>>,
        b: LvalueRef<Const<p4_less_than_comparable_elements_Key>>,
    ) -> bool {
        let a = (a.as_ptr() as *const p4_less_than_comparable_elements_Key);
        let b = (b.as_ptr() as *const p4_less_than_comparable_elements_Key);
        {
            temporary!(__tmp_3: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_3 =
                            p4_less_than_comparable_elements_Key::operator_lt(&raw const (*a), b,)
                    );
                    <bool as ConvertibleTo<_>>::convert(&raw mut __v, RvalueRef::bind(&mut __tmp_3))
                });
                __v
            }
        }
    }
}
impl ThreeWayComparable for p4_user_three_way_elements_Version {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        __return: *mut libcc2rs::StrongOrdering,
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) {
        let a = (a.as_ptr() as *const p4_user_three_way_elements_Version);
        let b = (b.as_ptr() as *const p4_user_three_way_elements_Version);
        __return.write(p4_user_three_way_elements_Version::operator_cmp(
            &raw const (*a),
            b,
        ));
    }
}
impl
    LessThanComparable<
        p4_user_three_way_elements_Version,
        LvalueRef<Const<p4_user_three_way_elements_Version>>,
        LvalueRef<Const<p4_user_three_way_elements_Version>>,
    > for p4_user_three_way_elements_Version
{
    type Result = bool;
    unsafe fn less(
        __return: *mut bool,
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) {
        let a = (a.as_ptr() as *const p4_user_three_way_elements_Version);
        let b = (b.as_ptr() as *const p4_user_three_way_elements_Version);
        __return.write(libcc2rs::is_lt(
            p4_user_three_way_elements_Version::operator_cmp(&raw const (*a), b),
        ));
    }
    unsafe fn is_less(
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) -> bool {
        let a = (a.as_ptr() as *const p4_user_three_way_elements_Version);
        let b = (b.as_ptr() as *const p4_user_three_way_elements_Version);
        {
            temporary!(__tmp_4: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_4 = libcc2rs::is_lt(
                            p4_user_three_way_elements_Version::operator_cmp(&raw const (*a), b,)
                        )
                    );
                    <bool as ConvertibleTo<_>>::convert(&raw mut __v, RvalueRef::bind(&mut __tmp_4))
                });
                __v
            }
        }
    }
}
impl
    GreaterThanComparable<
        p4_user_three_way_elements_Version,
        LvalueRef<Const<p4_user_three_way_elements_Version>>,
        LvalueRef<Const<p4_user_three_way_elements_Version>>,
    > for p4_user_three_way_elements_Version
{
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut bool,
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) {
        let a = (a.as_ptr() as *const p4_user_three_way_elements_Version);
        let b = (b.as_ptr() as *const p4_user_three_way_elements_Version);
        __return.write(libcc2rs::is_gt(
            p4_user_three_way_elements_Version::operator_cmp(&raw const (*a), b),
        ));
    }
    unsafe fn is_greater(
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) -> bool {
        let a = (a.as_ptr() as *const p4_user_three_way_elements_Version);
        let b = (b.as_ptr() as *const p4_user_three_way_elements_Version);
        {
            temporary!(__tmp_5: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_5 = libcc2rs::is_gt(
                            p4_user_three_way_elements_Version::operator_cmp(&raw const (*a), b,)
                        )
                    );
                    <bool as ConvertibleTo<_>>::convert(&raw mut __v, RvalueRef::bind(&mut __tmp_5))
                });
                __v
            }
        }
    }
}
impl
    LessEqualComparable<
        p4_user_three_way_elements_Version,
        LvalueRef<Const<p4_user_three_way_elements_Version>>,
        LvalueRef<Const<p4_user_three_way_elements_Version>>,
    > for p4_user_three_way_elements_Version
{
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut bool,
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) {
        let a = (a.as_ptr() as *const p4_user_three_way_elements_Version);
        let b = (b.as_ptr() as *const p4_user_three_way_elements_Version);
        __return.write(libcc2rs::is_lteq(
            p4_user_three_way_elements_Version::operator_cmp(&raw const (*a), b),
        ));
    }
    unsafe fn is_less_equal(
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) -> bool {
        let a = (a.as_ptr() as *const p4_user_three_way_elements_Version);
        let b = (b.as_ptr() as *const p4_user_three_way_elements_Version);
        {
            temporary!(__tmp_6: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_6 = libcc2rs::is_lteq(
                            p4_user_three_way_elements_Version::operator_cmp(&raw const (*a), b,)
                        )
                    );
                    <bool as ConvertibleTo<_>>::convert(&raw mut __v, RvalueRef::bind(&mut __tmp_6))
                });
                __v
            }
        }
    }
}
impl
    GreaterEqualComparable<
        p4_user_three_way_elements_Version,
        LvalueRef<Const<p4_user_three_way_elements_Version>>,
        LvalueRef<Const<p4_user_three_way_elements_Version>>,
    > for p4_user_three_way_elements_Version
{
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut bool,
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) {
        let a = (a.as_ptr() as *const p4_user_three_way_elements_Version);
        let b = (b.as_ptr() as *const p4_user_three_way_elements_Version);
        __return.write(libcc2rs::is_gteq(
            p4_user_three_way_elements_Version::operator_cmp(&raw const (*a), b),
        ));
    }
    unsafe fn is_greater_equal(
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) -> bool {
        let a = (a.as_ptr() as *const p4_user_three_way_elements_Version);
        let b = (b.as_ptr() as *const p4_user_three_way_elements_Version);
        {
            temporary!(__tmp_7: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_7 = libcc2rs::is_gteq(
                            p4_user_three_way_elements_Version::operator_cmp(&raw const (*a), b,)
                        )
                    );
                    <bool as ConvertibleTo<_>>::convert(&raw mut __v, RvalueRef::bind(&mut __tmp_7))
                });
                __v
            }
        }
    }
}
impl
    NotEqualComparable<
        p4_user_three_way_elements_Version,
        LvalueRef<Const<p4_user_three_way_elements_Version>>,
        LvalueRef<Const<p4_user_three_way_elements_Version>>,
    > for p4_user_three_way_elements_Version
{
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut bool,
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) {
        let a = (a.as_ptr() as *const p4_user_three_way_elements_Version);
        let b = (b.as_ptr() as *const p4_user_three_way_elements_Version);
        __return.write(!(p4_user_three_way_elements_Version::operator_eq(&raw const (*a), b)));
    }
    unsafe fn is_not_equal(
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) -> bool {
        let a = (a.as_ptr() as *const p4_user_three_way_elements_Version);
        let b = (b.as_ptr() as *const p4_user_three_way_elements_Version);
        {
            temporary!(__tmp_8: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_8 =
                            !(p4_user_three_way_elements_Version::operator_eq(&raw const (*a), b,))
                    );
                    <bool as ConvertibleTo<_>>::convert(&raw mut __v, RvalueRef::bind(&mut __tmp_8))
                });
                __v
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
