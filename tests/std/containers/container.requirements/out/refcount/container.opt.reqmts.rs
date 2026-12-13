extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    object!(a, (CxxVector<i32>), |a| Constructor::constructor(
        (a.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::constructor(
        (b.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 3,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(c, (CxxVector<i32>), |c| Constructor::constructor(
        (c.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 0,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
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
pub fn test_1() {
    object!(a, (CxxVector<p4_less_than_comparable_elements_Key>), |a| {
        Constructor::constructor(
            (a.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    p4_less_than_comparable_elements_Key { v: 1 },
                    p4_less_than_comparable_elements_Key { v: 2 },
                ]))))
                .decay(),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    object!(b, (CxxVector<p4_less_than_comparable_elements_Key>), |b| {
        Constructor::constructor(
            (b.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    p4_less_than_comparable_elements_Key { v: 1 },
                    p4_less_than_comparable_elements_Key { v: 3 },
                ]))))
                .decay(),
                2,
            ))))
            .as_pointer())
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
pub fn test_2() {
    object!(a, (CxxVector<p4_user_three_way_elements_Version>), |a| {
        Constructor::constructor(
            (a.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    p4_user_three_way_elements_Version { major: 1 },
                    p4_user_three_way_elements_Version { major: 2 },
                ]))))
                .decay(),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    object!(b, (CxxVector<p4_user_three_way_elements_Version>), |b| {
        Constructor::constructor(
            (b.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    p4_user_three_way_elements_Version { major: 1 },
                    p4_user_three_way_elements_Version { major: 3 },
                ]))))
                .decay(),
                2,
            ))))
            .as_pointer())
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
    object!(a, (CxxVector<f64>), |a| Constructor::constructor(
        (a.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from(
                [((f32::NAN) as f64), 1_f64,]
            ))))
            .decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, (CxxVector<f64>), |b| Constructor::constructor(
        (b.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from(
                [((f32::NAN) as f64), 2_f64,]
            ))))
            .decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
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
    object!(a, (CxxVector<CxxVector<i32>>), |a| {
        temporary!(__tmp_0: Value<Box<[ CxxVector<i32> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        Constructor::constructor(
            (a.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(__tmp_0, {
                    Constructor::constructor(
                        (__tmp_0.as_pointer().decay().offset(0)),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            (Rc::new(RefCell::new(Box::<[_]>::from([1])))).decay(),
                            1,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    );
                    Constructor::constructor(
                        (__tmp_0.as_pointer().decay().offset(1)),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            (Rc::new(RefCell::new(Box::<[_]>::from([2])))).decay(),
                            1,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    );
                })
                .decay(),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    object!(b, (CxxVector<CxxVector<i32>>), |b| {
        temporary!(__tmp_1: Value<Box<[ CxxVector<i32> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        Constructor::constructor(
            (b.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(__tmp_1, {
                    Constructor::constructor(
                        (__tmp_1.as_pointer().decay().offset(0)),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            (Rc::new(RefCell::new(Box::<[_]>::from([1])))).decay(),
                            1,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    );
                    Constructor::constructor(
                        (__tmp_1.as_pointer().decay().offset(1)),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            (Rc::new(RefCell::new(Box::<[_]>::from([2, 0])))).decay(),
                            2,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    );
                })
                .decay(),
                2,
            ))))
            .as_pointer())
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
impl
    Cpp17EqualityComparable<
        p4_user_three_way_elements_Version,
        LvalueRef<Const<p4_user_three_way_elements_Version>>,
        LvalueRef<Const<p4_user_three_way_elements_Version>>,
    > for p4_user_three_way_elements_Version
{
    type EqualResult = bool;
    fn equal(
        __return: Ptr<bool>,
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return
            .write(({ p4_user_three_way_elements_Version::operator_eq((a).clone(), (b).clone()) }));
    }
    fn is_equal(
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_2: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_2 = Rc::new(RefCell::new(
                            ({
                                p4_user_three_way_elements_Version::operator_eq(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_2.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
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
    fn less(
        __return: Ptr<bool>,
        a: LvalueRef<Const<p4_less_than_comparable_elements_Key>>,
        b: LvalueRef<Const<p4_less_than_comparable_elements_Key>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ p4_less_than_comparable_elements_Key::operator_lt((a).clone(), (b).clone()) }),
        );
    }
    fn is_less(
        a: LvalueRef<Const<p4_less_than_comparable_elements_Key>>,
        b: LvalueRef<Const<p4_less_than_comparable_elements_Key>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_3: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_3 = Rc::new(RefCell::new(
                            ({
                                p4_less_than_comparable_elements_Key::operator_lt(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_3.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl ThreeWayComparable for p4_user_three_way_elements_Version {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(
        __return: Ptr<libcc2rs::StrongOrdering>,
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ p4_user_three_way_elements_Version::operator_cmp((a).clone(), (b).clone()) }),
        );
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
    fn less(
        __return: Ptr<bool>,
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ p4_user_three_way_elements_Version::operator_cmp((a).clone(), (b).clone()) }),
        ));
    }
    fn is_less(
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_4: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_4 = Rc::new(RefCell::new(libcc2rs::is_lt(
                            ({
                                p4_user_three_way_elements_Version::operator_cmp(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        )))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_4.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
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
    fn greater(
        __return: Ptr<bool>,
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({ p4_user_three_way_elements_Version::operator_cmp((a).clone(), (b).clone()) }),
        ));
    }
    fn is_greater(
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_5: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_5 = Rc::new(RefCell::new(libcc2rs::is_gt(
                            ({
                                p4_user_three_way_elements_Version::operator_cmp(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        )))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_5.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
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
    fn less_equal(
        __return: Ptr<bool>,
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({ p4_user_three_way_elements_Version::operator_cmp((a).clone(), (b).clone()) }),
        ));
    }
    fn is_less_equal(
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_6: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_6 = Rc::new(RefCell::new(libcc2rs::is_lteq(
                            ({
                                p4_user_three_way_elements_Version::operator_cmp(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        )))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_6.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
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
    fn greater_equal(
        __return: Ptr<bool>,
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({ p4_user_three_way_elements_Version::operator_cmp((a).clone(), (b).clone()) }),
        ));
    }
    fn is_greater_equal(
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_7: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_7 = Rc::new(RefCell::new(libcc2rs::is_gteq(
                            ({
                                p4_user_three_way_elements_Version::operator_cmp(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        )))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_7.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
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
    fn not_equal(
        __return: Ptr<bool>,
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            !({ p4_user_three_way_elements_Version::operator_eq((a).clone(), (b).clone()) }),
        );
    }
    fn is_not_equal(
        a: LvalueRef<Const<p4_user_three_way_elements_Version>>,
        b: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_8: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_8 = Rc::new(RefCell::new(
                            !({
                                p4_user_three_way_elements_Version::operator_eq(
                                    (a).clone(),
                                    (b).clone(),
                                )
                            })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_8.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn __cpp2rust_init_globals() {}
