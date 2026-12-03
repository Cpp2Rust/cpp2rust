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
)]
#[byte_size(4)]
pub struct p1_each_relation_is_an_operator_Score {
    #[offset(0)]
    pub points: i32,
}
impl LessThanComparable for p1_each_relation_is_an_operator_Score {
    fn less(this: Ptr<Self>, other: Ptr<p1_each_relation_is_an_operator_Score>) -> bool {
        return ({ this.with(|__s| __s.points) } < { other.with(|__s| __s.points) });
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
    assert!(({ LessThanComparable::less(low.as_pointer(), high.as_pointer(),) }));
    assert!(({ PartiallyOrderedWith::greater(high.as_pointer(), low.as_pointer(),) }));
    assert!(({ PartiallyOrderedWith::less_equal(low.as_pointer(), high.as_pointer(),) }));
    assert!(({ PartiallyOrderedWith::less_equal(low.as_pointer(), low.as_pointer(),) }));
    assert!(({ PartiallyOrderedWith::greater_equal(high.as_pointer(), low.as_pointer(),) }));
    assert!(!({ PartiallyOrderedWith::greater_equal(low.as_pointer(), high.as_pointer(),) }));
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
)]
#[byte_size(4)]
pub struct p1_relations_from_three_way_Level {
    #[offset(0)]
    pub depth: i32,
}
impl p1_relations_from_three_way_Level {
    pub fn operator_cmp(
        this: Ptr<Self>,
        other: Ptr<p1_relations_from_three_way_Level>,
    ) -> std::cmp::Ordering {
        return std::cmp::Ord::cmp(
            &(this.with(|__s| __s.depth)),
            &(other.with(|__s| __s.depth)),
        );
    }
}
impl LessThanComparable for p1_relations_from_three_way_Level {
    fn less(this: Ptr<Self>, other: Ptr<Self>) -> bool {
        p1_relations_from_three_way_Level::operator_cmp(this.clone(), other.clone())
            == std::cmp::Ordering::Less
    }
}
pub fn test_4() {
    let shallow: Value<p1_relations_from_three_way_Level> =
        Rc::new(RefCell::new(p1_relations_from_three_way_Level { depth: 1 }));
    let deep: Value<p1_relations_from_three_way_Level> =
        Rc::new(RefCell::new(p1_relations_from_three_way_Level { depth: 5 }));
    assert!(
        ({
            p1_relations_from_three_way_Level::operator_cmp(shallow.as_pointer(), deep.as_pointer())
        }) == std::cmp::Ordering::Less
    );
    assert!(
        ({
            p1_relations_from_three_way_Level::operator_cmp(deep.as_pointer(), shallow.as_pointer())
        }) == std::cmp::Ordering::Greater
    );
    assert!(
        ({
            p1_relations_from_three_way_Level::operator_cmp(shallow.as_pointer(), deep.as_pointer())
        }) != std::cmp::Ordering::Greater
    );
    assert!(
        ({
            p1_relations_from_three_way_Level::operator_cmp(
                shallow.as_pointer(),
                shallow.as_pointer(),
            )
        }) != std::cmp::Ordering::Greater
    );
    assert!(
        ({
            p1_relations_from_three_way_Level::operator_cmp(deep.as_pointer(), shallow.as_pointer())
        }) != std::cmp::Ordering::Less
    );
    assert!(
        !(({
            p1_relations_from_three_way_Level::operator_cmp(shallow.as_pointer(), deep.as_pointer())
        }) != std::cmp::Ordering::Less)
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
)]
#[byte_size(4)]
pub struct p1_operator_preferred_over_three_way_Level {
    #[offset(0)]
    pub depth: i32,
}
impl p1_operator_preferred_over_three_way_Level {
    pub fn operator_cmp(
        this: Ptr<Self>,
        other: Ptr<p1_operator_preferred_over_three_way_Level>,
    ) -> std::cmp::Ordering {
        return std::cmp::Ord::cmp(
            &(this.with(|__s| __s.depth)),
            &(other.with(|__s| __s.depth)),
        );
    }
}
impl LessThanComparable for p1_operator_preferred_over_three_way_Level {
    fn less(this: Ptr<Self>, other: Ptr<Self>) -> bool {
        p1_operator_preferred_over_three_way_Level::operator_cmp(this.clone(), other.clone())
            == std::cmp::Ordering::Less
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
    assert!(({ PartiallyOrderedWith::greater(deep.as_pointer(), shallow.as_pointer(),) }));
    assert!((greater_calls_5.with(|rc| *rc.borrow()) == 1));
    assert!(
        ({
            p1_operator_preferred_over_three_way_Level::operator_cmp(
                shallow.as_pointer(),
                deep.as_pointer(),
            )
        }) == std::cmp::Ordering::Less
    );
    assert!(
        ({
            p1_operator_preferred_over_three_way_Level::operator_cmp(
                deep.as_pointer(),
                shallow.as_pointer(),
            )
        }) != std::cmp::Ordering::Less
    );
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
impl PartiallyOrderedWith for p1_each_relation_is_an_operator_Score {
    fn greater(this: Ptr<Self>, other: Ptr<p1_each_relation_is_an_operator_Score>) -> bool {
        (*greater_calls_0.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.points) } > { other.with(|__s| __s.points) });
    }
    fn less_equal(this: Ptr<Self>, other: Ptr<p1_each_relation_is_an_operator_Score>) -> bool {
        (*less_equal_calls_1.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.points) } <= { other.with(|__s| __s.points) });
    }
    fn greater_equal(this: Ptr<Self>, other: Ptr<p1_each_relation_is_an_operator_Score>) -> bool {
        (*greater_equal_calls_2.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.points) } >= { other.with(|__s| __s.points) });
    }
    fn less(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        <Self as LessThanComparable>::less(lhs, rhs)
    }
}
impl PartiallyOrderedWith for p1_operator_preferred_over_three_way_Level {
    fn greater(this: Ptr<Self>, other: Ptr<p1_operator_preferred_over_three_way_Level>) -> bool {
        (*greater_calls_5.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.depth) } > { other.with(|__s| __s.depth) });
    }
    fn less(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        <Self as LessThanComparable>::less(lhs, rhs)
    }
    fn less_equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        p1_operator_preferred_over_three_way_Level::operator_cmp(lhs.clone(), rhs.clone())
            != std::cmp::Ordering::Greater
    }
    fn greater_equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        p1_operator_preferred_over_three_way_Level::operator_cmp(lhs.clone(), rhs.clone())
            != std::cmp::Ordering::Less
    }
}
impl PartiallyOrderedWith for p1_relations_from_three_way_Level {
    fn less(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        <Self as LessThanComparable>::less(lhs, rhs)
    }
    fn greater(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        p1_relations_from_three_way_Level::operator_cmp(lhs.clone(), rhs.clone())
            == std::cmp::Ordering::Greater
    }
    fn less_equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        p1_relations_from_three_way_Level::operator_cmp(lhs.clone(), rhs.clone())
            != std::cmp::Ordering::Greater
    }
    fn greater_equal(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        p1_relations_from_three_way_Level::operator_cmp(lhs.clone(), rhs.clone())
            != std::cmp::Ordering::Less
    }
}
impl WeaklyEqualityComparableWith for p1_each_relation_is_an_operator_Score {
    fn equal(this: Ptr<Self>, other: Ptr<p1_each_relation_is_an_operator_Score>) -> bool {
        return ({ this.with(|__s| __s.points) } == { other.with(|__s| __s.points) });
    }
}
impl WeaklyEqualityComparableWith for p1_relations_from_three_way_Level {
    fn equal(this: Ptr<Self>, other: Ptr<p1_relations_from_three_way_Level>) -> bool {
        return ({ this.with(|__s| __s.depth) } == { other.with(|__s| __s.depth) });
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = greater_calls_0.with(|_| ());
    let _ = less_equal_calls_1.with(|_| ());
    let _ = greater_equal_calls_2.with(|_| ());
    let _ = greater_calls_5.with(|_| ());
}
