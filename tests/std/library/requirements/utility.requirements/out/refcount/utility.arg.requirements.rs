extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static less_calls_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct table29_member_operator_Version {
    #[offset(0)]
    pub major: i32,
    #[offset(4)]
    pub minor: i32,
}
impl table29_member_operator_Version {
    pub fn operator_lt(this: Ptr<Self>, other: Ptr<table29_member_operator_Version>) -> bool {
        (*less_calls_0.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.major) } < { other.with(|__s| __s.major) })
            || (({ this.with(|__s| __s.major) } == { other.with(|__s| __s.major) })
                && ({ this.with(|__s| __s.minor) } < { other.with(|__s| __s.minor) }));
    }
}
impl LessThanComparable for table29_member_operator_Version {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<table29_member_operator_Version>>,
        __rhs: LvalueRef<Const<table29_member_operator_Version>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ table29_member_operator_Version::operator_lt((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<table29_member_operator_Version>>,
        __rhs: LvalueRef<Const<table29_member_operator_Version>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            table29_member_operator_Version::operator_lt((__lhs).clone(), (__rhs).clone())
        });
    }
}
pub fn test_1() {
    let old_version: Value<table29_member_operator_Version> =
        Rc::new(RefCell::new(table29_member_operator_Version {
            major: 1,
            minor: 4,
        }));
    let new_version: Value<table29_member_operator_Version> =
        Rc::new(RefCell::new(table29_member_operator_Version {
            major: 2,
            minor: 0,
        }));
    assert!(
        (if <table29_member_operator_Version as LessThanComparable>::is_less(
            LvalueRef::<Const<table29_member_operator_Version>>::bind(
                old_version.as_pointer().clone()
            ),
            LvalueRef::<Const<table29_member_operator_Version>>::bind(
                new_version.as_pointer().clone()
            ),
        ) {
            new_version.as_pointer()
        } else {
            old_version.as_pointer()
        }
        .with(|__s| __s.major)
            == 2)
    );
    assert!(
        (if <table29_member_operator_Version as LessThanComparable>::is_less(
            LvalueRef::<Const<table29_member_operator_Version>>::bind(
                new_version.as_pointer().clone()
            ),
            LvalueRef::<Const<table29_member_operator_Version>>::bind(
                old_version.as_pointer().clone()
            ),
        ) {
            new_version.as_pointer()
        } else {
            old_version.as_pointer()
        }
        .with(|__s| __s.major)
            == 1)
    );
    assert!((less_calls_0.with(|rc| *rc.borrow()) == 2));
    let versions: Value<Vec<table29_member_operator_Version>> = Rc::new(RefCell::new(Vec::from([
        table29_member_operator_Version { major: 2, minor: 1 },
        table29_member_operator_Version { major: 1, minor: 9 },
        table29_member_operator_Version { major: 2, minor: 0 },
    ])));
    {
        let mut __tmp_0 = { versions.decay().begin() };
        let __n = versions.decay().end().iter_distance(&__tmp_0);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_0.iter_at(__x), &__tmp_0.iter_at(__y)));
        reorder(__order, |__i| __tmp_0.iter_at(__i));
    };
    assert!(
        ({ { (*versions.borrow())[0_usize] }.major } == 1)
            && ({ { (*versions.borrow())[0_usize] }.minor } == 9)
    );
    assert!(
        ({ { (*versions.borrow())[1_usize] }.major } == 2)
            && ({ { (*versions.borrow())[1_usize] }.minor } == 0)
    );
    assert!(
        ({ { (*versions.borrow())[2_usize] }.major } == 2)
            && ({ { (*versions.borrow())[2_usize] }.minor } == 1)
    );
    assert!(( {let __it: Value<RandomAccessIterator<table29_member_operator_Version > > = Rc::new(RefCell::new(versions .decay() .begin() )); let __last: Value<RandomAccessIterator<table29_member_operator_Version > > = Rc::new(RefCell::new(versions .decay() .end() )); let mut __best = __it.borrow().clone(); if <RandomAccessIterator<table29_member_operator_Version >  as WeaklyEqualityComparableWith>::is_not_equal( LvalueRef::<Const<RandomAccessIterator<table29_member_operator_Version > >>::bind(__it.as_pointer()), LvalueRef::<Const<RandomAccessIterator<table29_member_operator_Version > >>::bind(__last.as_pointer()), ) { __it.borrow_mut().iter_inc(); while <RandomAccessIterator<table29_member_operator_Version >  as WeaklyEqualityComparableWith>::is_not_equal( LvalueRef::<Const<RandomAccessIterator<table29_member_operator_Version > >>::bind(__it.as_pointer()), LvalueRef::<Const<RandomAccessIterator<table29_member_operator_Version > >>::bind(__last.as_pointer()), ) { if <table29_member_operator_Version  as LessThanComparable>::is_less( LvalueRef::<Const<table29_member_operator_Version >>::bind(__best.iter_deref()), LvalueRef::<Const<table29_member_operator_Version >>::bind(__it.borrow().iter_deref()), ) { __best = __it.borrow().clone(); } __it.borrow_mut().iter_inc(); } } __best} .iter_deref() .with(|__s| __s . minor ) == 1 ) );
    let downloads: Value<
        Map<table29_member_operator_Version, (Value<table29_member_operator_Version>, Value<i32>)>,
    > = Rc::new(RefCell::new(Map::new()));
    match (new_version.as_pointer(),) {
        (__tmp_1,) => ({ (*downloads.borrow_mut()).subscript(__tmp_1, || 0_i32) }),
    }
    .write(7);
    match (old_version.as_pointer(),) {
        (__tmp_2,) => ({ (*downloads.borrow_mut()).subscript(__tmp_2, || 0_i32) }),
    }
    .write(3);
    {
        match (new_version.as_pointer(),) {
            (__tmp_3,) => ({ (*downloads.borrow_mut()).subscript(__tmp_3, || 0_i32) }),
        }
        .with_mut(|__v| *__v = *__v + 1)
    };
    assert!(({ ((*downloads.borrow()).len() == 2_usize) }));
    assert!(
        ((*(*downloads
            .as_pointer()
            .with(
                |__m: &Map<
                    table29_member_operator_Version,
                    (Value<table29_member_operator_Version>, Value<i32>),
                >| __m.begin()
            )
            .iter_deref()
            .upgrade()
            .deref())
        .1
        .borrow())
            == 3)
    );
    assert!(
        ((match (new_version.as_pointer(),) {
            (__tmp_4,) => {
                ({ (*downloads.borrow_mut()).subscript(__tmp_4, || 0_i32) })
            }
        }
        .read())
            == 8)
    );
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Weight {
    #[offset(0)]
    pub grams: i32,
}
impl table29_other_operator_shapes_Weight {
    pub fn operator_lt(this: Ptr<Self>, mut other: table29_other_operator_shapes_Weight) -> bool {
        return (this.with(|__s| __s.grams) < other.grams);
    }
}
impl LessThanComparable for table29_other_operator_shapes_Weight {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Weight>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Weight>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                table29_other_operator_shapes_Weight::operator_lt((__lhs).clone(), {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Weight>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Weight>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            table29_other_operator_shapes_Weight::operator_lt((__lhs).clone(), {
                (*__rhs.upgrade().deref())
            })
        });
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Height {
    #[offset(0)]
    pub millimeters: i32,
}
impl LessThanComparable for table29_other_operator_shapes_Height {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_lt_2((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Height>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_lt_2((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn operator_lt_2(
    lhs: Ptr<table29_other_operator_shapes_Height>,
    rhs: Ptr<table29_other_operator_shapes_Height>,
) -> bool {
    return ({ lhs.with(|__s| __s.millimeters) } < { rhs.with(|__s| __s.millimeters) });
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct table29_other_operator_shapes_Depth {
    #[offset(0)]
    pub millimeters: i32,
}
impl table29_other_operator_shapes_Depth {
    pub fn operator_cmp(
        this: Ptr<Self>,
        other: Ptr<table29_other_operator_shapes_Depth>,
    ) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.millimeters)),
            &(other.with(|__s| __s.millimeters)),
        ));
    }
}
impl LessThanComparable for table29_other_operator_shapes_Depth {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
}
impl PartiallyOrderedWith for table29_other_operator_shapes_Depth {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_greater(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRef<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(
            ({
                table29_other_operator_shapes_Depth::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
}
pub fn test_3() {
    assert!(
        ({
            let __tmp_5: Value<table29_other_operator_shapes_Weight> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Weight {
                    grams: 3,
                }));
            let __tmp_6: Value<table29_other_operator_shapes_Weight> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Weight {
                    grams: 5,
                }));
            if <table29_other_operator_shapes_Weight as LessThanComparable>::is_less(
                LvalueRef::<Const<table29_other_operator_shapes_Weight>>::bind(
                    (__tmp_5.as_pointer()).clone(),
                ),
                LvalueRef::<Const<table29_other_operator_shapes_Weight>>::bind(
                    (__tmp_6.as_pointer()).clone(),
                ),
            ) {
                (__tmp_6.as_pointer())
            } else {
                (__tmp_5.as_pointer())
            }
            .with(|__s| __s.grams)
        } == 5)
    );
    assert!(
        ({
            let __tmp_7: Value<table29_other_operator_shapes_Height> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Height {
                    millimeters: 50,
                }));
            let __tmp_8: Value<table29_other_operator_shapes_Height> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Height {
                    millimeters: 30,
                }));
            if <table29_other_operator_shapes_Height as LessThanComparable>::is_less(
                LvalueRef::<Const<table29_other_operator_shapes_Height>>::bind(
                    (__tmp_7.as_pointer()).clone(),
                ),
                LvalueRef::<Const<table29_other_operator_shapes_Height>>::bind(
                    (__tmp_8.as_pointer()).clone(),
                ),
            ) {
                (__tmp_7.as_pointer())
            } else {
                (__tmp_8.as_pointer())
            }
            .with(|__s| __s.millimeters)
        } == 30)
    );
    assert!(
        ({
            let __tmp_9: Value<table29_other_operator_shapes_Depth> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Depth {
                    millimeters: 7,
                }));
            let __tmp_10: Value<table29_other_operator_shapes_Depth> =
                Rc::new(RefCell::new(table29_other_operator_shapes_Depth {
                    millimeters: 4,
                }));
            if <table29_other_operator_shapes_Depth as LessThanComparable>::is_less(
                LvalueRef::<Const<table29_other_operator_shapes_Depth>>::bind(
                    (__tmp_9.as_pointer()).clone(),
                ),
                LvalueRef::<Const<table29_other_operator_shapes_Depth>>::bind(
                    (__tmp_10.as_pointer()).clone(),
                ),
            ) {
                (__tmp_10.as_pointer())
            } else {
                (__tmp_9.as_pointer())
            }
            .with(|__s| __s.millimeters)
        } == 7)
    );
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct pairs_spec_p3_members_order_pairs_Rank {
    #[offset(0)]
    pub value: i32,
}
impl pairs_spec_p3_members_order_pairs_Rank {
    pub fn operator_lt(
        this: Ptr<Self>,
        other: Ptr<pairs_spec_p3_members_order_pairs_Rank>,
    ) -> bool {
        return ({ this.with(|__s| __s.value) } < { other.with(|__s| __s.value) });
    }
}
impl LessThanComparable for pairs_spec_p3_members_order_pairs_Rank {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
        __rhs: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                pairs_spec_p3_members_order_pairs_Rank::operator_lt(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
        __rhs: LvalueRef<Const<pairs_spec_p3_members_order_pairs_Rank>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            pairs_spec_p3_members_order_pairs_Rank::operator_lt((__lhs).clone(), (__rhs).clone())
        });
    }
}
pub fn test_4() {
    let low: Value<(Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)> =
        Rc::new(RefCell::new((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 1 }),
            )),
            Rc::new(RefCell::new(9)),
        )));
    let high: Value<(Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)> =
        Rc::new(RefCell::new((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 2 }),
            )),
            Rc::new(RefCell::new(0)),
        )));
    let high_later: Value<(Value<pairs_spec_p3_members_order_pairs_Rank>, Value<i32>)> =
        Rc::new(RefCell::new((
            Rc::new(RefCell::new(
                (pairs_spec_p3_members_order_pairs_Rank { value: 2 }),
            )),
            Rc::new(RefCell::new(5)),
        )));
    assert!(<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less( LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(low .as_pointer() ), LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(high .as_pointer() ), ) );
    assert!(<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less( LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(high .as_pointer() ), LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(high_later .as_pointer() ), ) );
    assert!(<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less( LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(low .as_pointer() ), LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(high_later .as_pointer() ), ) );
    assert!(!<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less( LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(high .as_pointer() ), LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(low .as_pointer() ), ) );
    assert!(!<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less( LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(high_later .as_pointer() ), LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(high .as_pointer() ), ) );
    assert!(! ( ( <(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) as LessThanComparable>::is_less( LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(high .as_pointer() ), LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)>>::bind(low .as_pointer() ), ) ) ) );
    assert!(
        ({
            ( (*(*if <(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >)  as LessThanComparable>::is_less( LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) >>::bind(low .as_pointer() .clone()), LvalueRef::<Const<(Value<pairs_spec_p3_members_order_pairs_Rank >, Value<i32 >) >>::bind(high .as_pointer() .clone()), ) { high .as_pointer()  } else { low .as_pointer()  } .upgrade().deref()) .1.borrow()) == 0 )
        })
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_3() });
    ({ test_4() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = less_calls_0.with(|_| ());
}
