extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static greater_calls_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static less_equal_calls_1: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static greater_equal_calls_2: Value<i32> = Rc::new(RefCell::new(0));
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
#[byte_size(4)]
pub struct p1_each_relation_is_an_operator_Score {
    #[offset(0)]
    pub points: i32,
}
impl p1_each_relation_is_an_operator_Score {
    pub fn operator_eq(this: Ptr<Self>, other: Ptr<p1_each_relation_is_an_operator_Score>) -> bool {
        return ({ this.with(|__s| __s.points) } == { other.with(|__s| __s.points) });
    }
    pub fn operator_lt(this: Ptr<Self>, other: Ptr<p1_each_relation_is_an_operator_Score>) -> bool {
        return ({ this.with(|__s| __s.points) } < { other.with(|__s| __s.points) });
    }
    pub fn operator_gt(this: Ptr<Self>, other: Ptr<p1_each_relation_is_an_operator_Score>) -> bool {
        (*greater_calls_0.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.points) } > { other.with(|__s| __s.points) });
    }
    pub fn operator_le(this: Ptr<Self>, other: Ptr<p1_each_relation_is_an_operator_Score>) -> bool {
        (*less_equal_calls_1.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.points) } <= { other.with(|__s| __s.points) });
    }
    pub fn operator_ge(this: Ptr<Self>, other: Ptr<p1_each_relation_is_an_operator_Score>) -> bool {
        (*greater_equal_calls_2.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.points) } >= { other.with(|__s| __s.points) });
    }
}
impl Cpp17EqualityComparable for p1_each_relation_is_an_operator_Score {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                p1_each_relation_is_an_operator_Score::operator_eq((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    fn is_equal(
        __lhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            p1_each_relation_is_an_operator_Score::operator_eq((__lhs).clone(), (__rhs).clone())
        });
    }
}
impl WeaklyEqualityComparableWith for p1_each_relation_is_an_operator_Score {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            !({
                p1_each_relation_is_an_operator_Score::operator_eq((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({
            p1_each_relation_is_an_operator_Score::operator_eq((__lhs).clone(), (__rhs).clone())
        });
    }
}
impl LessThanComparable for p1_each_relation_is_an_operator_Score {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                p1_each_relation_is_an_operator_Score::operator_lt((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            p1_each_relation_is_an_operator_Score::operator_lt((__lhs).clone(), (__rhs).clone())
        });
    }
}
impl PartiallyOrderedWith for p1_each_relation_is_an_operator_Score {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                p1_each_relation_is_an_operator_Score::operator_lt((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            p1_each_relation_is_an_operator_Score::operator_lt((__lhs).clone(), (__rhs).clone())
        });
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                p1_each_relation_is_an_operator_Score::operator_gt((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    fn is_greater(
        __lhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            p1_each_relation_is_an_operator_Score::operator_gt((__lhs).clone(), (__rhs).clone())
        });
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                p1_each_relation_is_an_operator_Score::operator_le((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            p1_each_relation_is_an_operator_Score::operator_le((__lhs).clone(), (__rhs).clone())
        });
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                p1_each_relation_is_an_operator_Score::operator_ge((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRef<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            p1_each_relation_is_an_operator_Score::operator_ge((__lhs).clone(), (__rhs).clone())
        });
    }
}
pub fn test_3() {
    let low: Value<p1_each_relation_is_an_operator_Score> =
        Rc::new(RefCell::new(p1_each_relation_is_an_operator_Score {
            points: 10,
        }));
    let high: Value<p1_each_relation_is_an_operator_Score> =
        Rc::new(RefCell::new(p1_each_relation_is_an_operator_Score {
            points: 20,
        }));
    assert!(
        ({
            p1_each_relation_is_an_operator_Score::operator_lt(low.as_pointer(), high.as_pointer())
        })
    );
    assert!(
        ({
            p1_each_relation_is_an_operator_Score::operator_gt(high.as_pointer(), low.as_pointer())
        })
    );
    assert!(
        ({
            p1_each_relation_is_an_operator_Score::operator_le(low.as_pointer(), high.as_pointer())
        })
    );
    assert!(
        ({
            p1_each_relation_is_an_operator_Score::operator_le(low.as_pointer(), low.as_pointer())
        })
    );
    assert!(
        ({
            p1_each_relation_is_an_operator_Score::operator_ge(high.as_pointer(), low.as_pointer())
        })
    );
    assert!(
        !({
            p1_each_relation_is_an_operator_Score::operator_ge(low.as_pointer(), high.as_pointer())
        })
    );
    assert!((greater_calls_0.with(|rc| *rc.borrow()) == 1));
    assert!((less_equal_calls_1.with(|rc| *rc.borrow()) == 2));
    assert!((greater_equal_calls_2.with(|rc| *rc.borrow()) == 2));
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
pub struct p1_relations_from_three_way_Level {
    #[offset(0)]
    pub depth: i32,
}
impl p1_relations_from_three_way_Level {
    pub fn operator_eq(this: Ptr<Self>, other: Ptr<p1_relations_from_three_way_Level>) -> bool {
        return ({ this.with(|__s| __s.depth) } == { other.with(|__s| __s.depth) });
    }
    pub fn operator_cmp(
        this: Ptr<Self>,
        other: Ptr<p1_relations_from_three_way_Level>,
    ) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.depth)),
            &(other.with(|__s| __s.depth)),
        ));
    }
}
impl Cpp17EqualityComparable for p1_relations_from_three_way_Level {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ p1_relations_from_three_way_Level::operator_eq((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    fn is_equal(
        __lhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            p1_relations_from_three_way_Level::operator_eq((__lhs).clone(), (__rhs).clone())
        });
    }
}
impl WeaklyEqualityComparableWith for p1_relations_from_three_way_Level {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            !({ p1_relations_from_three_way_Level::operator_eq((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({
            p1_relations_from_three_way_Level::operator_eq((__lhs).clone(), (__rhs).clone())
        });
    }
}
impl LessThanComparable for p1_relations_from_three_way_Level {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ p1_relations_from_three_way_Level::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({ p1_relations_from_three_way_Level::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
}
impl PartiallyOrderedWith for p1_relations_from_three_way_Level {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ p1_relations_from_three_way_Level::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({ p1_relations_from_three_way_Level::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({ p1_relations_from_three_way_Level::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater(
        __lhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(
            ({ p1_relations_from_three_way_Level::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({ p1_relations_from_three_way_Level::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(
            ({ p1_relations_from_three_way_Level::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({ p1_relations_from_three_way_Level::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(
            ({ p1_relations_from_three_way_Level::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
}
impl ThreeWayComparable for p1_relations_from_three_way_Level {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(
        __lhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_relations_from_three_way_Level>>,
    ) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            p1_relations_from_three_way_Level::operator_cmp((__lhs).clone(), (__rhs).clone())
        });
    }
}
pub fn test_4() {
    let shallow: Value<p1_relations_from_three_way_Level> =
        Rc::new(RefCell::new(p1_relations_from_three_way_Level { depth: 1 }));
    let deep: Value<p1_relations_from_three_way_Level> =
        Rc::new(RefCell::new(p1_relations_from_three_way_Level { depth: 5 }));
    assert!(libcc2rs::is_lt(
        ({
            p1_relations_from_three_way_Level::operator_cmp(shallow.as_pointer(), deep.as_pointer())
        })
    ));
    assert!(libcc2rs::is_gt(
        ({
            p1_relations_from_three_way_Level::operator_cmp(deep.as_pointer(), shallow.as_pointer())
        })
    ));
    assert!(libcc2rs::is_lteq(
        ({
            p1_relations_from_three_way_Level::operator_cmp(shallow.as_pointer(), deep.as_pointer())
        })
    ));
    assert!(libcc2rs::is_lteq(
        ({
            p1_relations_from_three_way_Level::operator_cmp(
                shallow.as_pointer(),
                shallow.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_gteq(
        ({
            p1_relations_from_three_way_Level::operator_cmp(deep.as_pointer(), shallow.as_pointer())
        })
    ));
    assert!(
        !(libcc2rs::is_gteq(
            ({
                p1_relations_from_three_way_Level::operator_cmp(
                    shallow.as_pointer(),
                    deep.as_pointer(),
                )
            })
        ))
    );
}
thread_local!(
    pub static greater_calls_5: Value<i32> = Rc::new(RefCell::new(0));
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
#[byte_size(4)]
pub struct p1_operator_preferred_over_three_way_Level {
    #[offset(0)]
    pub depth: i32,
}
impl p1_operator_preferred_over_three_way_Level {
    pub fn operator_cmp(
        this: Ptr<Self>,
        other: Ptr<p1_operator_preferred_over_three_way_Level>,
    ) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.depth)),
            &(other.with(|__s| __s.depth)),
        ));
    }
    pub fn operator_gt(
        this: Ptr<Self>,
        other: Ptr<p1_operator_preferred_over_three_way_Level>,
    ) -> bool {
        (*greater_calls_5.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.depth) } > { other.with(|__s| __s.depth) });
    }
}
impl LessThanComparable for p1_operator_preferred_over_three_way_Level {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                p1_operator_preferred_over_three_way_Level::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                p1_operator_preferred_over_three_way_Level::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
}
impl PartiallyOrderedWith for p1_operator_preferred_over_three_way_Level {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                p1_operator_preferred_over_three_way_Level::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                p1_operator_preferred_over_three_way_Level::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                p1_operator_preferred_over_three_way_Level::operator_gt(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    fn is_greater(
        __lhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            p1_operator_preferred_over_three_way_Level::operator_gt(
                (__lhs).clone(),
                (__rhs).clone(),
            )
        });
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({
                p1_operator_preferred_over_three_way_Level::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(
            ({
                p1_operator_preferred_over_three_way_Level::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({
                p1_operator_preferred_over_three_way_Level::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRef<Const<p1_operator_preferred_over_three_way_Level>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(
            ({
                p1_operator_preferred_over_three_way_Level::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
}
pub fn test_6() {
    let shallow: Value<p1_operator_preferred_over_three_way_Level> =
        Rc::new(RefCell::new(p1_operator_preferred_over_three_way_Level {
            depth: 1,
        }));
    let deep: Value<p1_operator_preferred_over_three_way_Level> =
        Rc::new(RefCell::new(p1_operator_preferred_over_three_way_Level {
            depth: 5,
        }));
    assert!(
        ({
            p1_operator_preferred_over_three_way_Level::operator_gt(
                deep.as_pointer(),
                shallow.as_pointer(),
            )
        })
    );
    assert!((greater_calls_5.with(|rc| *rc.borrow()) == 1));
    assert!(libcc2rs::is_lt(
        ({
            p1_operator_preferred_over_three_way_Level::operator_cmp(
                shallow.as_pointer(),
                deep.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_gteq(
        ({
            p1_operator_preferred_over_three_way_Level::operator_cmp(
                deep.as_pointer(),
                shallow.as_pointer(),
            )
        })
    ));
    assert!((greater_calls_5.with(|rc| *rc.borrow()) == 1));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_3() });
    ({ test_4() });
    ({ test_6() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = greater_calls_0.with(|_| ());
    let _ = less_equal_calls_1.with(|_| ());
    let _ = greater_equal_calls_2.with(|_| ());
    let _ = greater_calls_5.with(|_| ());
}
