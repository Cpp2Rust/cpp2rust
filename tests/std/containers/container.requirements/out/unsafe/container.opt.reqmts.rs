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
    object!(a, (CxxVector<i32>), |a| Constructor::construct(
        (a),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::construct(
        (b),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 3,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    object!(c, (CxxVector<i32>), |c| Constructor::construct(
        (c),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 0,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let mut __v: libcc2rs::StrongOrdering = ZeroInitialization::zero_init();
                    (&raw mut __v).write(CxxVector::compare_three_way(
                        (&mut a).bind_lvalue_const(),
                        (&mut b).bind_lvalue_const(),
                    ));
                    __v
                }),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_LESS));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let mut __v: libcc2rs::StrongOrdering = ZeroInitialization::zero_init();
                    (&raw mut __v).write(CxxVector::compare_three_way(
                        (&mut b).bind_lvalue_const(),
                        (&mut a).bind_lvalue_const(),
                    ));
                    __v
                }),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_GREATER));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let mut __v: libcc2rs::StrongOrdering = ZeroInitialization::zero_init();
                    (&raw mut __v).write(CxxVector::compare_three_way(
                        (&mut a).bind_lvalue_const(),
                        (&mut a).bind_lvalue_const(),
                    ));
                    __v
                }),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_EQUAL));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let mut __v: libcc2rs::StrongOrdering = ZeroInitialization::zero_init();
                    (&raw mut __v).write(CxxVector::compare_three_way(
                        (&mut a).bind_lvalue_const(),
                        (&mut c).bind_lvalue_const(),
                    ));
                    __v
                }),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_LESS));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_less_than_comparable_elements_Key {
    pub v: i32,
}
impl p4_less_than_comparable_elements_Key {
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<p4_less_than_comparable_elements_Key>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p4_less_than_comparable_elements_Key);
        let o = (o.as_ptr() as *const p4_less_than_comparable_elements_Key);
        return (((*this).v) < ((*o).v));
    }
}
pub unsafe fn test_1() {
    object!(a, (CxxVector<p4_less_than_comparable_elements_Key>), |a| {
        Constructor::construct(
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
        Constructor::construct(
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
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let mut __v: libcc2rs::WeakOrdering = ZeroInitialization::zero_init();
                    (&raw mut __v).write(CxxVector::compare_three_way(
                        (&mut a).bind_lvalue_const(),
                        (&mut b).bind_lvalue_const(),
                    ));
                    __v
                }),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::WEAK_ORDERING_LESS));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let mut __v: libcc2rs::WeakOrdering = ZeroInitialization::zero_init();
                    (&raw mut __v).write(CxxVector::compare_three_way(
                        (&mut b).bind_lvalue_const(),
                        (&mut a).bind_lvalue_const(),
                    ));
                    __v
                }),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::WEAK_ORDERING_GREATER));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let mut __v: libcc2rs::WeakOrdering = ZeroInitialization::zero_init();
                    (&raw mut __v).write(CxxVector::compare_three_way(
                        (&mut a).bind_lvalue_const(),
                        (&mut a).bind_lvalue_const(),
                    ));
                    __v
                }),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::WEAK_ORDERING_EQUIVALENT));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ((((is_lt(CxxVector::compare_three_way(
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
        ))))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_user_three_way_elements_Version {
    pub major: i32,
}
impl p4_user_three_way_elements_Version {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const p4_user_three_way_elements_Version);
        let o = (o.as_ptr() as *const p4_user_three_way_elements_Version);
        if (((*this).major) < ((*o).major)) {
            return (libcc2rs::STRONG_ORDERING_LESS);
        }
        if (((*this).major) > ((*o).major)) {
            return (libcc2rs::STRONG_ORDERING_GREATER);
        }
        return (libcc2rs::STRONG_ORDERING_EQUAL);
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p4_user_three_way_elements_Version);
        let o = (o.as_ptr() as *const p4_user_three_way_elements_Version);
        return (((*this).major) == ((*o).major));
    }
}
pub unsafe fn test_2() {
    object!(a, (CxxVector<p4_user_three_way_elements_Version>), |a| {
        Constructor::construct(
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
        Constructor::construct(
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
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let mut __v: libcc2rs::StrongOrdering = ZeroInitialization::zero_init();
                    (&raw mut __v).write(CxxVector::compare_three_way(
                        (&mut a).bind_lvalue_const(),
                        (&mut b).bind_lvalue_const(),
                    ));
                    __v
                }),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_LESS));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        (((!Cpp17EqualityComparable::is_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )) && (is_lt(CxxVector::compare_three_way(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )))) && (is_gt(CxxVector::compare_three_way(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        ))))
    );
}
pub unsafe fn test_3() {
    object!(a, (CxxVector<f64>), |a| Constructor::construct(
        (a),
        (
            (&mut (CxxInitializerList::new(
                (&mut ([((f32::NAN) as f64), 1_f64,]) as *const f64),
                2
            )))
                .bind_parameter_object(),
        )
    ));
    object!(b, (CxxVector<f64>), |b| Constructor::construct(
        (b),
        (
            (&mut (CxxInitializerList::new(
                (&mut ([((f32::NAN) as f64), 2_f64,]) as *const f64),
                2
            )))
                .bind_parameter_object(),
        )
    ));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let mut __v: libcc2rs::PartialOrdering = ZeroInitialization::zero_init();
                    (&raw mut __v).write(CxxVector::compare_three_way(
                        (&mut a).bind_lvalue_const(),
                        (&mut b).bind_lvalue_const(),
                    ));
                    __v
                }),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::PARTIAL_ORDERING_UNORDERED));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ((((!(is_lt(CxxVector::compare_three_way(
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
            )))))
    );
}
pub unsafe fn test_4() {
    object!(a, (CxxVector<CxxVector<i32>>), |a| {
        temporary!(__tmp_0: [ CxxVector<i32> ; 2] = ZeroInitialization::zero_init());
        Constructor::construct(
            (a),
            ((&mut (CxxInitializerList::new(
                (temporary!(__tmp_0, {
                    Constructor::construct(
                        (&raw mut (*&raw mut __tmp_0)[0]),
                        (
                            (&mut (CxxInitializerList::new((&mut ([1]) as *const i32), 1)))
                                .bind_parameter_object(),
                        ),
                    );
                    Constructor::construct(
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
        Constructor::construct(
            (b),
            ((&mut (CxxInitializerList::new(
                (temporary!(__tmp_1, {
                    Constructor::construct(
                        (&raw mut (*&raw mut __tmp_1)[0]),
                        (
                            (&mut (CxxInitializerList::new((&mut ([1]) as *const i32), 1)))
                                .bind_parameter_object(),
                        ),
                    );
                    Constructor::construct(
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
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let mut __v: libcc2rs::StrongOrdering = ZeroInitialization::zero_init();
                    (&raw mut __v).write(CxxVector::compare_three_way(
                        (&mut a).bind_lvalue_const(),
                        (&mut b).bind_lvalue_const(),
                    ));
                    __v
                }),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_LESS));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ((is_lt(CxxVector::compare_three_way(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))) && (!Cpp17EqualityComparable::is_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )))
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
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p4_user_three_way_elements_Version
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p4_less_than_comparable_elements_Key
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
impl ThreeWayComparable for p4_user_three_way_elements_Version {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) -> libcc2rs::StrongOrdering {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        Self::operator_cmp(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p4_less_than_comparable_elements_Key {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p4_user_three_way_elements_Version {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p4_less_than_comparable_elements_Key {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p4_user_three_way_elements_Version {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p4_user_three_way_elements_Version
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
impl GreaterThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p4_user_three_way_elements_Version
{
    type GreaterResult = bool;
    unsafe fn greater(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(libcc2rs::is_gt(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))),
        ));
    }
}
impl LessEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p4_user_three_way_elements_Version
{
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut bool,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(libcc2rs::is_lteq(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))),
        ));
    }
}
impl GreaterEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p4_user_three_way_elements_Version
{
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut bool,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(libcc2rs::is_gteq(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))),
        ));
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p4_user_three_way_elements_Version
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(!(Self::operator_eq(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
