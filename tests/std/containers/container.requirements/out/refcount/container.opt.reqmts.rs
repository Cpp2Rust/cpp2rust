extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    object!(a, (CxxVector<i32>), |a| Constructor::construct(
        (a.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::construct(
        (b.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 3,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(c, (CxxVector<i32>), |c| Constructor::construct(
        (c.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 0,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let __v: Value<libcc2rs::StrongOrdering> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(CxxVector::compare_three_way(
                        (a.as_pointer()).bind_lvalue_const(),
                        (b.as_pointer()).bind_lvalue_const(),
                    ));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let __v: Value<libcc2rs::StrongOrdering> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(CxxVector::compare_three_way(
                        (b.as_pointer()).bind_lvalue_const(),
                        (a.as_pointer()).bind_lvalue_const(),
                    ));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({ (*libcc2rs::strong_ordering_greater().upgrade().deref()) }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let __v: Value<libcc2rs::StrongOrdering> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(CxxVector::compare_three_way(
                        (a.as_pointer()).bind_lvalue_const(),
                        (a.as_pointer()).bind_lvalue_const(),
                    ));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({ (*libcc2rs::strong_ordering_equal().upgrade().deref()) }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let __v: Value<libcc2rs::StrongOrdering> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(CxxVector::compare_three_way(
                        (a.as_pointer()).bind_lvalue_const(),
                        (c.as_pointer()).bind_lvalue_const(),
                    ));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p4_less_than_comparable_elements_Key {
    #[offset(0)]
    pub v: i32,
}
impl p4_less_than_comparable_elements_Key {
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<p4_less_than_comparable_elements_Key>>,
    ) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) });
    }
}
pub fn test_1() {
    object!(a, (CxxVector<p4_less_than_comparable_elements_Key>), |a| {
        Constructor::construct(
            (a.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    p4_less_than_comparable_elements_Key { v: 1 },
                    p4_less_than_comparable_elements_Key { v: 2 },
                ]))))
                .decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    object!(b, (CxxVector<p4_less_than_comparable_elements_Key>), |b| {
        Constructor::construct(
            (b.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    p4_less_than_comparable_elements_Key { v: 1 },
                    p4_less_than_comparable_elements_Key { v: 3 },
                ]))))
                .decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let __v: Value<libcc2rs::WeakOrdering> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(CxxVector::compare_three_way(
                        (a.as_pointer()).bind_lvalue_const(),
                        (b.as_pointer()).bind_lvalue_const(),
                    ));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({ (*libcc2rs::weak_ordering_less().upgrade().deref()) }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let __v: Value<libcc2rs::WeakOrdering> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(CxxVector::compare_three_way(
                        (b.as_pointer()).bind_lvalue_const(),
                        (a.as_pointer()).bind_lvalue_const(),
                    ));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({ (*libcc2rs::weak_ordering_greater().upgrade().deref()) }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let __v: Value<libcc2rs::WeakOrdering> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(CxxVector::compare_three_way(
                        (a.as_pointer()).bind_lvalue_const(),
                        (a.as_pointer()).bind_lvalue_const(),
                    ));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({ (*libcc2rs::weak_ordering_equivalent().upgrade().deref()) }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ((((is_lt(CxxVector::compare_three_way(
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
        ))))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p4_user_three_way_elements_Version {
    #[offset(0)]
    pub major: i32,
}
impl p4_user_three_way_elements_Version {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
        let o = o.as_pointer();
        if ({ this.with(|__s| __s.major) } < { o.with(|__s| __s.major) }) {
            return (*libcc2rs::strong_ordering_less().upgrade().deref());
        }
        if ({ this.with(|__s| __s.major) } > { o.with(|__s| __s.major) }) {
            return (*libcc2rs::strong_ordering_greater().upgrade().deref());
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<p4_user_three_way_elements_Version>>,
    ) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.major) } == { o.with(|__s| __s.major) });
    }
}
pub fn test_2() {
    object!(a, (CxxVector<p4_user_three_way_elements_Version>), |a| {
        Constructor::construct(
            (a.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    p4_user_three_way_elements_Version { major: 1 },
                    p4_user_three_way_elements_Version { major: 2 },
                ]))))
                .decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    object!(b, (CxxVector<p4_user_three_way_elements_Version>), |b| {
        Constructor::construct(
            (b.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    p4_user_three_way_elements_Version { major: 1 },
                    p4_user_three_way_elements_Version { major: 3 },
                ]))))
                .decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let __v: Value<libcc2rs::StrongOrdering> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(CxxVector::compare_three_way(
                        (a.as_pointer()).bind_lvalue_const(),
                        (b.as_pointer()).bind_lvalue_const(),
                    ));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        (((!Cpp17EqualityComparable::is_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )) && (is_lt(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))) && (is_gt(CxxVector::compare_three_way(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        ))))
    );
}
pub fn test_3() {
    object!(a, (CxxVector<f64>), |a| Constructor::construct(
        (a.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from(
                [((f32::NAN) as f64), 1_f64,]
            ))))
            .decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, (CxxVector<f64>), |b| Constructor::construct(
        (b.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from(
                [((f32::NAN) as f64), 2_f64,]
            ))))
            .decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let __v: Value<libcc2rs::PartialOrdering> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(CxxVector::compare_three_way(
                        (a.as_pointer()).bind_lvalue_const(),
                        (b.as_pointer()).bind_lvalue_const(),
                    ));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({ (*libcc2rs::partial_ordering_unordered().upgrade().deref()) }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ((((!(is_lt(CxxVector::compare_three_way(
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
            )))))
    );
}
pub fn test_4() {
    object!(a, (CxxVector<CxxVector<i32>>), |a| {
        temporary!(__tmp_0: Value<Box<[ CxxVector<i32> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        Constructor::construct(
            (a.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(__tmp_0, {
                    Constructor::construct(
                        (__tmp_0.as_pointer().decay().offset(0)),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            ((Rc::new(RefCell::new(Box::<[_]>::from([1])))).decay()),
                            1,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    );
                    Constructor::construct(
                        (__tmp_0.as_pointer().decay().offset(1)),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            ((Rc::new(RefCell::new(Box::<[_]>::from([2])))).decay()),
                            1,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    );
                })
                .decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    object!(b, (CxxVector<CxxVector<i32>>), |b| {
        temporary!(__tmp_1: Value<Box<[ CxxVector<i32> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        Constructor::construct(
            (b.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(__tmp_1, {
                    Constructor::construct(
                        (__tmp_1.as_pointer().decay().offset(0)),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            ((Rc::new(RefCell::new(Box::<[_]>::from([1])))).decay()),
                            1,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    );
                    Constructor::construct(
                        (__tmp_1.as_pointer().decay().offset(1)),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            ((Rc::new(RefCell::new(Box::<[_]>::from([2, 0])))).decay()),
                            2,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    );
                })
                .decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    let __v: Value<libcc2rs::StrongOrdering> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(CxxVector::compare_three_way(
                        (a.as_pointer()).bind_lvalue_const(),
                        (b.as_pointer()).bind_lvalue_const(),
                    ));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ((is_lt(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))) && (!Cpp17EqualityComparable::is_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))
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
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p4_user_three_way_elements_Version
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p4_less_than_comparable_elements_Key
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl ThreeWayComparable for p4_user_three_way_elements_Version {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> libcc2rs::StrongOrdering {
        let a = a.as_pointer();
        let b = b.as_pointer();
        ({ Self::operator_cmp(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) })
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p4_less_than_comparable_elements_Key {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p4_user_three_way_elements_Version {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for p4_less_than_comparable_elements_Key {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for p4_user_three_way_elements_Version {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p4_user_three_way_elements_Version
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ Self::operator_cmp(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl GreaterThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p4_user_three_way_elements_Version
{
    type GreaterResult = bool;
    fn greater(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({ Self::operator_cmp(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl LessEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p4_user_three_way_elements_Version
{
    type LessEqualResult = bool;
    fn less_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({ Self::operator_cmp(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl GreaterEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p4_user_three_way_elements_Version
{
    type GreaterEqualResult = bool;
    fn greater_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({ Self::operator_cmp(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p4_user_three_way_elements_Version
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            !({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
pub fn __cpp2rust_init_globals() {}
