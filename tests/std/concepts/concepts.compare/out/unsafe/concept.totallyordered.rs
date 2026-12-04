extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut greater_calls_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut less_equal_calls_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut greater_equal_calls_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct p1_each_relation_is_an_operator_Score {
    pub points: i32,
}
impl p1_each_relation_is_an_operator_Score {
    pub unsafe fn operator_eq(
        this: *const Self,
        other: *const p1_each_relation_is_an_operator_Score,
    ) -> bool {
        return (((*this).points) == ((*other).points));
    }
    pub unsafe fn operator_lt(
        this: *const Self,
        other: *const p1_each_relation_is_an_operator_Score,
    ) -> bool {
        return (((*this).points) < ((*other).points));
    }
    pub unsafe fn operator_gt(
        this: *const Self,
        other: *const p1_each_relation_is_an_operator_Score,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_0)).prefix_inc();
        return (((*this).points) > ((*other).points));
    }
    pub unsafe fn operator_le(
        this: *const Self,
        other: *const p1_each_relation_is_an_operator_Score,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut less_equal_calls_1)).prefix_inc();
        return (((*this).points) <= ((*other).points));
    }
    pub unsafe fn operator_ge(
        this: *const Self,
        other: *const p1_each_relation_is_an_operator_Score,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut greater_equal_calls_2)).prefix_inc();
        return (((*this).points) >= ((*other).points));
    }
}
impl Cpp17EqualityComparableUnsafe for p1_each_relation_is_an_operator_Score {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let __rhs = (__rhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        __return.write(
            (unsafe {
                p1_each_relation_is_an_operator_Score::operator_eq(&raw const (*__lhs), __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let __rhs = (__rhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        return (unsafe {
            p1_each_relation_is_an_operator_Score::operator_eq(&raw const (*__lhs), __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for p1_each_relation_is_an_operator_Score {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let __rhs = (__rhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        __return.write(
            !(unsafe {
                p1_each_relation_is_an_operator_Score::operator_eq(&raw const (*__lhs), __rhs)
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let __rhs = (__rhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        return !(unsafe {
            p1_each_relation_is_an_operator_Score::operator_eq(&raw const (*__lhs), __rhs)
        });
    }
}
impl LessThanComparableUnsafe for p1_each_relation_is_an_operator_Score {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let __rhs = (__rhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        __return.write(
            (unsafe {
                p1_each_relation_is_an_operator_Score::operator_lt(&raw const (*__lhs), __rhs)
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let __rhs = (__rhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        return (unsafe {
            p1_each_relation_is_an_operator_Score::operator_lt(&raw const (*__lhs), __rhs)
        });
    }
}
impl PartiallyOrderedWithUnsafe for p1_each_relation_is_an_operator_Score {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let __rhs = (__rhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        __return.write(
            (unsafe {
                p1_each_relation_is_an_operator_Score::operator_lt(&raw const (*__lhs), __rhs)
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let __rhs = (__rhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        return (unsafe {
            p1_each_relation_is_an_operator_Score::operator_lt(&raw const (*__lhs), __rhs)
        });
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let __rhs = (__rhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        __return.write(
            (unsafe {
                p1_each_relation_is_an_operator_Score::operator_gt(&raw const (*__lhs), __rhs)
            }),
        );
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let __rhs = (__rhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        return (unsafe {
            p1_each_relation_is_an_operator_Score::operator_gt(&raw const (*__lhs), __rhs)
        });
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let __rhs = (__rhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        __return.write(
            (unsafe {
                p1_each_relation_is_an_operator_Score::operator_le(&raw const (*__lhs), __rhs)
            }),
        );
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let __rhs = (__rhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        return (unsafe {
            p1_each_relation_is_an_operator_Score::operator_le(&raw const (*__lhs), __rhs)
        });
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let __rhs = (__rhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        __return.write(
            (unsafe {
                p1_each_relation_is_an_operator_Score::operator_ge(&raw const (*__lhs), __rhs)
            }),
        );
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
        __rhs: LvalueRefUnsafe<Const<p1_each_relation_is_an_operator_Score>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        let __rhs = (__rhs.as_ptr() as *const p1_each_relation_is_an_operator_Score);
        return (unsafe {
            p1_each_relation_is_an_operator_Score::operator_ge(&raw const (*__lhs), __rhs)
        });
    }
}
pub unsafe fn test_3() {
    let mut low: p1_each_relation_is_an_operator_Score =
        p1_each_relation_is_an_operator_Score { points: 10 };
    let mut high: p1_each_relation_is_an_operator_Score =
        p1_each_relation_is_an_operator_Score { points: 20 };
    assert!(
        (unsafe { p1_each_relation_is_an_operator_Score::operator_lt(&raw const low, &high,) })
    );
    assert!(
        (unsafe { p1_each_relation_is_an_operator_Score::operator_gt(&raw const high, &low,) })
    );
    assert!(
        (unsafe { p1_each_relation_is_an_operator_Score::operator_le(&raw const low, &high,) })
    );
    assert!(
        (unsafe {
            let _other: *const p1_each_relation_is_an_operator_Score = &low;
            p1_each_relation_is_an_operator_Score::operator_le(&raw const low, _other)
        })
    );
    assert!(
        (unsafe { p1_each_relation_is_an_operator_Score::operator_ge(&raw const high, &low,) })
    );
    assert!(
        !(unsafe { p1_each_relation_is_an_operator_Score::operator_ge(&raw const low, &high,) })
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_0)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut less_equal_calls_1)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut greater_equal_calls_2)) == (2)));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct p1_relations_from_three_way_Level {
    pub depth: i32,
}
impl p1_relations_from_three_way_Level {
    pub unsafe fn operator_eq(
        this: *const Self,
        other: *const p1_relations_from_three_way_Level,
    ) -> bool {
        return (((*this).depth) == ((*other).depth));
    }
    pub unsafe fn operator_cmp(
        this: *const Self,
        other: *const p1_relations_from_three_way_Level,
    ) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).depth),
            &((*other).depth),
        ));
    }
}
impl Cpp17EqualityComparableUnsafe for p1_relations_from_three_way_Level {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_relations_from_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_relations_from_three_way_Level);
        __return.write(
            (unsafe { p1_relations_from_three_way_Level::operator_eq(&raw const (*__lhs), __rhs) }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_relations_from_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_relations_from_three_way_Level);
        return (unsafe {
            p1_relations_from_three_way_Level::operator_eq(&raw const (*__lhs), __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for p1_relations_from_three_way_Level {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_relations_from_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_relations_from_three_way_Level);
        __return.write(
            !(unsafe {
                p1_relations_from_three_way_Level::operator_eq(&raw const (*__lhs), __rhs)
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_relations_from_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_relations_from_three_way_Level);
        return !(unsafe {
            p1_relations_from_three_way_Level::operator_eq(&raw const (*__lhs), __rhs)
        });
    }
}
impl LessThanComparableUnsafe for p1_relations_from_three_way_Level {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_relations_from_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_relations_from_three_way_Level);
        __return.write(libcc2rs::is_lt(
            (unsafe {
                p1_relations_from_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_relations_from_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_relations_from_three_way_Level);
        return libcc2rs::is_lt(
            (unsafe {
                p1_relations_from_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
}
impl PartiallyOrderedWithUnsafe for p1_relations_from_three_way_Level {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_relations_from_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_relations_from_three_way_Level);
        __return.write(libcc2rs::is_lt(
            (unsafe {
                p1_relations_from_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_relations_from_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_relations_from_three_way_Level);
        return libcc2rs::is_lt(
            (unsafe {
                p1_relations_from_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_relations_from_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_relations_from_three_way_Level);
        __return.write(libcc2rs::is_gt(
            (unsafe {
                p1_relations_from_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_relations_from_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_relations_from_three_way_Level);
        return libcc2rs::is_gt(
            (unsafe {
                p1_relations_from_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_relations_from_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_relations_from_three_way_Level);
        __return.write(libcc2rs::is_lteq(
            (unsafe {
                p1_relations_from_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_relations_from_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_relations_from_three_way_Level);
        return libcc2rs::is_lteq(
            (unsafe {
                p1_relations_from_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_relations_from_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_relations_from_three_way_Level);
        __return.write(libcc2rs::is_gteq(
            (unsafe {
                p1_relations_from_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_relations_from_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_relations_from_three_way_Level);
        return libcc2rs::is_gteq(
            (unsafe {
                p1_relations_from_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
}
impl ThreeWayComparableUnsafe for p1_relations_from_three_way_Level {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        __lhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_relations_from_three_way_Level>>,
    ) -> Self::Category {
        let __lhs = (__lhs.as_ptr() as *const p1_relations_from_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_relations_from_three_way_Level);
        return (unsafe {
            p1_relations_from_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
        });
    }
}
pub unsafe fn test_4() {
    let mut shallow: p1_relations_from_three_way_Level =
        p1_relations_from_three_way_Level { depth: 1 };
    let mut deep: p1_relations_from_three_way_Level =
        p1_relations_from_three_way_Level { depth: 5 };
    assert!(libcc2rs::is_lt(
        (unsafe { p1_relations_from_three_way_Level::operator_cmp(&raw const shallow, &deep,) })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe { p1_relations_from_three_way_Level::operator_cmp(&raw const deep, &shallow,) })
    ));
    assert!(libcc2rs::is_lteq(
        (unsafe { p1_relations_from_three_way_Level::operator_cmp(&raw const shallow, &deep,) })
    ));
    assert!(libcc2rs::is_lteq(
        (unsafe {
            let _other: *const p1_relations_from_three_way_Level = &shallow;
            p1_relations_from_three_way_Level::operator_cmp(&raw const shallow, _other)
        })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe { p1_relations_from_three_way_Level::operator_cmp(&raw const deep, &shallow,) })
    ));
    assert!(
        !(libcc2rs::is_gteq(
            (unsafe {
                p1_relations_from_three_way_Level::operator_cmp(&raw const shallow, &deep)
            })
        ))
    );
}
pub static mut greater_calls_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct p1_operator_preferred_over_three_way_Level {
    pub depth: i32,
}
impl p1_operator_preferred_over_three_way_Level {
    pub unsafe fn operator_cmp(
        this: *const Self,
        other: *const p1_operator_preferred_over_three_way_Level,
    ) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).depth),
            &((*other).depth),
        ));
    }
    pub unsafe fn operator_gt(
        this: *const Self,
        other: *const p1_operator_preferred_over_three_way_Level,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_5)).prefix_inc();
        return (((*this).depth) > ((*other).depth));
    }
}
impl LessThanComparableUnsafe for p1_operator_preferred_over_three_way_Level {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        __return.write(libcc2rs::is_lt(
            (unsafe {
                p1_operator_preferred_over_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        return libcc2rs::is_lt(
            (unsafe {
                p1_operator_preferred_over_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
}
impl PartiallyOrderedWithUnsafe for p1_operator_preferred_over_three_way_Level {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        __return.write(libcc2rs::is_lt(
            (unsafe {
                p1_operator_preferred_over_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        return libcc2rs::is_lt(
            (unsafe {
                p1_operator_preferred_over_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        __return.write(
            (unsafe {
                p1_operator_preferred_over_three_way_Level::operator_gt(&raw const (*__lhs), __rhs)
            }),
        );
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        return (unsafe {
            p1_operator_preferred_over_three_way_Level::operator_gt(&raw const (*__lhs), __rhs)
        });
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        __return.write(libcc2rs::is_lteq(
            (unsafe {
                p1_operator_preferred_over_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        return libcc2rs::is_lteq(
            (unsafe {
                p1_operator_preferred_over_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        __return.write(libcc2rs::is_gteq(
            (unsafe {
                p1_operator_preferred_over_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
        __rhs: LvalueRefUnsafe<Const<p1_operator_preferred_over_three_way_Level>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        let __rhs = (__rhs.as_ptr() as *const p1_operator_preferred_over_three_way_Level);
        return libcc2rs::is_gteq(
            (unsafe {
                p1_operator_preferred_over_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
}
pub unsafe fn test_6() {
    let mut shallow: p1_operator_preferred_over_three_way_Level =
        p1_operator_preferred_over_three_way_Level { depth: 1 };
    let mut deep: p1_operator_preferred_over_three_way_Level =
        p1_operator_preferred_over_three_way_Level { depth: 5 };
    assert!(
        (unsafe {
            p1_operator_preferred_over_three_way_Level::operator_gt(&raw const deep, &shallow)
        })
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_5)) == (1)));
    assert!(libcc2rs::is_lt(
        (unsafe {
            p1_operator_preferred_over_three_way_Level::operator_cmp(&raw const shallow, &deep)
        })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe {
            p1_operator_preferred_over_three_way_Level::operator_cmp(&raw const deep, &shallow)
        })
    ));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_5)) == (1)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_3() });
    (unsafe { test_4() });
    (unsafe { test_6() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const greater_calls_0);
    std::cell::LazyCell::force(&*&raw const less_equal_calls_1);
    std::cell::LazyCell::force(&*&raw const greater_equal_calls_2);
    std::cell::LazyCell::force(&*&raw const greater_calls_5);
}
