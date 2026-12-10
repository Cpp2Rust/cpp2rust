extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    object!(a, CxxVector<i32>, |a| {
        temporary!(__tmp_1: Value<Box<[ i32 ]> > );
        temporary!(__tmp_0: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (a.clone()),
            (({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_1 = Rc::new(RefCell::new(Box::new([1, 2,]))));
                            __tmp_1.decay()
                        },
                        2
                    )))
                );
                __tmp_0.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<i32>, |b| {
        temporary!(__tmp_3: Value<Box<[ i32 ]> > );
        temporary!(__tmp_2: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (b.clone()),
            (({
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_3 = Rc::new(RefCell::new(Box::new([1, 3,]))));
                            __tmp_3.decay()
                        },
                        2
                    )))
                );
                __tmp_2.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(c, CxxVector<i32>, |c| {
        temporary!(__tmp_5: Value<Box<[ i32 ]> > );
        temporary!(__tmp_4: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (c.clone()),
            (({
                temporary!(
                    __tmp_4 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_5 = Rc::new(RefCell::new(Box::new([1, 2, 0,]))));
                            __tmp_5.decay()
                        },
                        3
                    )))
                );
                __tmp_4.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (a.as_pointer()).bind_lvalue_const(),
                (b.as_pointer()).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (b.as_pointer()).bind_lvalue_const(),
                (a.as_pointer()).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::strong_ordering_greater().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (a.as_pointer()).bind_lvalue_const(),
                (a.as_pointer()).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::strong_ordering_equal().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (a.as_pointer()).bind_lvalue_const(),
                (c.as_pointer()).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p4_less_than_comparable_elements_Key {
    #[offset(0)]
    pub v: i32,
}
impl p4_less_than_comparable_elements_Key {
    pub fn operator_lt(this: Ptr<Self>, o: Ptr<p4_less_than_comparable_elements_Key>) -> bool {
        return ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) });
    }
}
operators!(
    p4_less_than_comparable_elements_Key,
    is_less = |__lhs, __rhs| {
        ({ p4_less_than_comparable_elements_Key::operator_lt((__lhs).clone(), (__rhs).clone()) })
    },
);
pub fn test_1() {
    object!(a, CxxVector<p4_less_than_comparable_elements_Key>, |a| {
        temporary!(__tmp_7: Value<Box<[ p4_less_than_comparable_elements_Key ]> > );
        temporary!(__tmp_6: Value<CxxInitializerList<p4_less_than_comparable_elements_Key> >);
        Constructor::constructor(
            (a.clone()),
            (({
                temporary!(
                    __tmp_6 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(
                                __tmp_7 = Rc::new(RefCell::new(Box::new([
                                    p4_less_than_comparable_elements_Key { v: 1 },
                                    p4_less_than_comparable_elements_Key { v: 2 },
                                ])))
                            );
                            __tmp_7.decay()
                        },
                        2
                    )))
                );
                __tmp_6.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<p4_less_than_comparable_elements_Key>, |b| {
        temporary!(__tmp_9: Value<Box<[ p4_less_than_comparable_elements_Key ]> > );
        temporary!(__tmp_8: Value<CxxInitializerList<p4_less_than_comparable_elements_Key> >);
        Constructor::constructor(
            (b.clone()),
            (({
                temporary!(
                    __tmp_8 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(
                                __tmp_9 = Rc::new(RefCell::new(Box::new([
                                    p4_less_than_comparable_elements_Key { v: 1 },
                                    p4_less_than_comparable_elements_Key { v: 3 },
                                ])))
                            );
                            __tmp_9.decay()
                        },
                        2
                    )))
                );
                __tmp_8.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (a.as_pointer()).bind_lvalue_const(),
                (b.as_pointer()).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::weak_ordering_less().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (b.as_pointer()).bind_lvalue_const(),
                (a.as_pointer()).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::weak_ordering_greater().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (a.as_pointer()).bind_lvalue_const(),
                (a.as_pointer()).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::weak_ordering_equivalent().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!(
        (((is_lt(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))) && (is_gt(CxxVector::compare_three_way(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))) && (is_lteq(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))) && (is_gteq(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p4_user_three_way_elements_Version {
    #[offset(0)]
    pub major: i32,
}
impl p4_user_three_way_elements_Version {
    pub fn operator_cmp(
        this: Ptr<Self>,
        o: Ptr<p4_user_three_way_elements_Version>,
    ) -> libcc2rs::StrongOrdering {
        if ({ this.with(|__s| __s.major) } < { o.with(|__s| __s.major) }) {
            return (*libcc2rs::strong_ordering_less().upgrade().deref());
        }
        if ({ this.with(|__s| __s.major) } > { o.with(|__s| __s.major) }) {
            return (*libcc2rs::strong_ordering_greater().upgrade().deref());
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(this: Ptr<Self>, o: Ptr<p4_user_three_way_elements_Version>) -> bool {
        return ({ this.with(|__s| __s.major) } == { o.with(|__s| __s.major) });
    }
}
operators!(
    p4_user_three_way_elements_Version,
    is_equal = |__lhs, __rhs| {
        ({ p4_user_three_way_elements_Version::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
    is_not_equal = |__lhs, __rhs| {
        !({ p4_user_three_way_elements_Version::operator_eq((__lhs).clone(), (__rhs).clone()) })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                p4_user_three_way_elements_Version::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                p4_user_three_way_elements_Version::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                p4_user_three_way_elements_Version::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                p4_user_three_way_elements_Version::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({ p4_user_three_way_elements_Version::operator_cmp((__lhs).clone(), (__rhs).clone()) })
    },
);
pub fn test_2() {
    object!(a, CxxVector<p4_user_three_way_elements_Version>, |a| {
        temporary!(__tmp_11: Value<Box<[ p4_user_three_way_elements_Version ]> > );
        temporary!(__tmp_10: Value<CxxInitializerList<p4_user_three_way_elements_Version> >);
        Constructor::constructor(
            (a.clone()),
            (({
                temporary!(
                    __tmp_10 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(
                                __tmp_11 = Rc::new(RefCell::new(Box::new([
                                    p4_user_three_way_elements_Version { major: 1 },
                                    p4_user_three_way_elements_Version { major: 2 },
                                ])))
                            );
                            __tmp_11.decay()
                        },
                        2
                    )))
                );
                __tmp_10.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<p4_user_three_way_elements_Version>, |b| {
        temporary!(__tmp_13: Value<Box<[ p4_user_three_way_elements_Version ]> > );
        temporary!(__tmp_12: Value<CxxInitializerList<p4_user_three_way_elements_Version> >);
        Constructor::constructor(
            (b.clone()),
            (({
                temporary!(
                    __tmp_12 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(
                                __tmp_13 = Rc::new(RefCell::new(Box::new([
                                    p4_user_three_way_elements_Version { major: 1 },
                                    p4_user_three_way_elements_Version { major: 3 },
                                ])))
                            );
                            __tmp_13.decay()
                        },
                        2
                    )))
                );
                __tmp_12.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (a.as_pointer()).bind_lvalue_const(),
                (b.as_pointer()).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!(
        ((!Cpp17EqualityComparable::is_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )) && (is_lt(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))) && (is_gt(CxxVector::compare_three_way(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))
    );
}
pub fn test_3() {
    object!(a, CxxVector<f64>, |a| {
        temporary!(__tmp_15: Value<Box<[ f64 ]> > );
        temporary!(__tmp_14: Value<CxxInitializerList<f64> >);
        Constructor::constructor(
            (a.clone()),
            (({
                temporary!(
                    __tmp_14 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(
                                __tmp_15 =
                                    Rc::new(RefCell::new(Box::new([((f32::NAN) as f64), 1_f64,])))
                            );
                            __tmp_15.decay()
                        },
                        2
                    )))
                );
                __tmp_14.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<f64>, |b| {
        temporary!(__tmp_17: Value<Box<[ f64 ]> > );
        temporary!(__tmp_16: Value<CxxInitializerList<f64> >);
        Constructor::constructor(
            (b.clone()),
            (({
                temporary!(
                    __tmp_16 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(
                                __tmp_17 =
                                    Rc::new(RefCell::new(Box::new([((f32::NAN) as f64), 2_f64,])))
                            );
                            __tmp_17.decay()
                        },
                        2
                    )))
                );
                __tmp_16.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (a.as_pointer()).bind_lvalue_const(),
                (b.as_pointer()).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::partial_ordering_unordered().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!(
        (((!(is_lt(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))) && (!(is_gt(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))))
            && (!(is_lteq(CxxVector::compare_three_way(
                (a.as_pointer()).bind_lvalue_const(),
                (b.as_pointer()).bind_lvalue_const()
            )))))
            && (!(is_gteq(CxxVector::compare_three_way(
                (a.as_pointer()).bind_lvalue_const(),
                (b.as_pointer()).bind_lvalue_const()
            ))))
    );
}
pub fn test_4() {
    object!(a, CxxVector<CxxVector<i32>>, |a| {
        temporary!(__tmp_21: Value<Box<[ i32 ]> > );
        temporary!(__tmp_20: Value<CxxInitializerList<i32> >);
        temporary!(__tmp_23: Value<Box<[ i32 ]> > );
        temporary!(__tmp_22: Value<CxxInitializerList<i32> >);
        temporary!(__tmp_19: Value<Box<[ CxxVector<i32> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_18: Value<CxxInitializerList<CxxVector<i32>> >);
        Constructor::constructor(
            (a.clone()),
            (({
                temporary!(
                    __tmp_18 =
                        Rc::new(RefCell::new(CxxInitializerList::new(
                            {
                                temporary!(__tmp_19, {
                                    Constructor::constructor(
                                        (__tmp_19.as_pointer().decay().offset(0)),
                                        (({
                                            temporary!(
                                                __tmp_20 =
                                                    Rc::new(RefCell::new(CxxInitializerList::new(
                                                        {
                                                            temporary!(
                                                                __tmp_21 = Rc::new(RefCell::new(
                                                                    Box::new([1,])
                                                                ))
                                                            );
                                                            __tmp_21.decay()
                                                        },
                                                        1
                                                    )))
                                            );
                                            __tmp_20.as_pointer()
                                        })
                                        .bind_parameter_object(),),
                                    );
                                    Constructor::constructor(
                                        (__tmp_19.as_pointer().decay().offset(1)),
                                        (({
                                            temporary!(
                                                __tmp_22 =
                                                    Rc::new(RefCell::new(CxxInitializerList::new(
                                                        {
                                                            temporary!(
                                                                __tmp_23 = Rc::new(RefCell::new(
                                                                    Box::new([2,])
                                                                ))
                                                            );
                                                            __tmp_23.decay()
                                                        },
                                                        1
                                                    )))
                                            );
                                            __tmp_22.as_pointer()
                                        })
                                        .bind_parameter_object(),),
                                    );
                                });
                                __tmp_19.decay()
                            },
                            2
                        )))
                );
                __tmp_18.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(b, CxxVector<CxxVector<i32>>, |b| {
        temporary!(__tmp_27: Value<Box<[ i32 ]> > );
        temporary!(__tmp_26: Value<CxxInitializerList<i32> >);
        temporary!(__tmp_29: Value<Box<[ i32 ]> > );
        temporary!(__tmp_28: Value<CxxInitializerList<i32> >);
        temporary!(__tmp_25: Value<Box<[ CxxVector<i32> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_24: Value<CxxInitializerList<CxxVector<i32>> >);
        Constructor::constructor(
            (b.clone()),
            (({
                temporary!(
                    __tmp_24 =
                        Rc::new(RefCell::new(CxxInitializerList::new(
                            {
                                temporary!(__tmp_25, {
                                    Constructor::constructor(
                                        (__tmp_25.as_pointer().decay().offset(0)),
                                        (({
                                            temporary!(
                                                __tmp_26 =
                                                    Rc::new(RefCell::new(CxxInitializerList::new(
                                                        {
                                                            temporary!(
                                                                __tmp_27 = Rc::new(RefCell::new(
                                                                    Box::new([1,])
                                                                ))
                                                            );
                                                            __tmp_27.decay()
                                                        },
                                                        1
                                                    )))
                                            );
                                            __tmp_26.as_pointer()
                                        })
                                        .bind_parameter_object(),),
                                    );
                                    Constructor::constructor(
                                        (__tmp_25.as_pointer().decay().offset(1)),
                                        (({
                                            temporary!(
                                                __tmp_28 =
                                                    Rc::new(RefCell::new(CxxInitializerList::new(
                                                        {
                                                            temporary!(
                                                                __tmp_29 = Rc::new(RefCell::new(
                                                                    Box::new([2, 0,])
                                                                ))
                                                            );
                                                            __tmp_29.decay()
                                                        },
                                                        2
                                                    )))
                                            );
                                            __tmp_28.as_pointer()
                                        })
                                        .bind_parameter_object(),),
                                    );
                                });
                                __tmp_25.decay()
                            },
                            2
                        )))
                );
                __tmp_24.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (CxxVector::compare_three_way(
                (a.as_pointer()).bind_lvalue_const(),
                (b.as_pointer()).bind_lvalue_const(),
            )),
        );
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    assert!(
        (is_lt(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))) && (!Cpp17EqualityComparable::is_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    ({ test_4() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
