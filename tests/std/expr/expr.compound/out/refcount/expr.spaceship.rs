extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    let mut small: i32 = 3;
    let mut large: i32 = 7;
    let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(small), &(large))),
    ));
    assert!((libcc2rs::is_lt(({ (*order.borrow()) }))));
    assert!(
        (libcc2rs::is_gt((libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(large), &(small))))))
    );
    assert!(
        (libcc2rs::is_eq((libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(small), &(small))))))
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(small), &(large)))),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::strong_ordering_less().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(large), &(small)))),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::strong_ordering_greater().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(small), &(small)))),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::strong_ordering_equal().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    let mut low: u32 = 1_u32;
    let mut high: u32 = 4000000000_u32;
    assert!(
        (libcc2rs::is_lt((libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(low), &(high))))))
    );
    assert!(
        (libcc2rs::is_gt((libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(high), &(low))))))
    );
    let mut negative: i64 = (-5_i32 as i64);
    let mut positive: i64 = 5_i64;
    assert!(
        (libcc2rs::is_lt(
            (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(negative), &(positive))))
        ))
    );
}
pub fn test_1() {
    let mut small: f64 = 1.5_f64;
    let mut large: f64 = 2.5_f64;
    let order: Value<libcc2rs::PartialOrdering> = Rc::new(RefCell::new(
        libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(&(small), &(large))),
    ));
    assert!((libcc2rs::is_lt(({ (*order.borrow()) }))));
    assert!(
        (libcc2rs::is_gt(
            (libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
                &(large),
                &(small)
            )))
        ))
    );
    assert!(
        (libcc2rs::is_eq(
            (libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
                &(small),
                &(small)
            )))
        ))
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                (libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
                    &(small),
                    &(large),
                ))),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::partial_ordering_less().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    let mut zero: f64 = 0_f64;
    let mut nan: f64 = (zero / zero);
    let unordered: Value<libcc2rs::PartialOrdering> = Rc::new(RefCell::new(
        libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(&(nan), &(small))),
    ));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(({ (*unordered.borrow()) }));
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::partial_ordering_unordered().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        (((!(libcc2rs::is_lt(({ (*unordered.borrow()) }))))
            && (!(libcc2rs::is_gt(({ (*unordered.borrow()) })))))
            && (!(libcc2rs::is_eq(({ (*unordered.borrow()) })))))
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                (libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
                    &(nan),
                    &(nan),
                ))),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::partial_ordering_unordered().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
}
pub fn test_2() {
    let values: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([10, 20, 30])));
    let mut first: Ptr<i32> = (values.decay().offset(0));
    let mut last: Ptr<i32> = (values.decay().offset(2));
    let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(first), &(last))),
    ));
    assert!((libcc2rs::is_lt(({ (*order.borrow()) }))));
    assert!(
        (libcc2rs::is_gt((libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(last), &(first))))))
    );
    assert!(
        (libcc2rs::is_eq((libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(first), &(first))))))
    );
}
pub fn as_weak_3(mut lhs: i32, mut rhs: i32) -> libcc2rs::WeakOrdering {
    return libcc2rs::WeakOrdering::from(
        (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(lhs), &(rhs)))),
    );
}
pub fn as_partial_4(mut lhs: i32, mut rhs: i32) -> libcc2rs::PartialOrdering {
    return libcc2rs::PartialOrdering::from(
        (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(lhs), &(rhs)))),
    );
}
pub fn test_5() {
    assert!((libcc2rs::is_lt(({ as_weak_3(1, 2,) }))));
    assert!((libcc2rs::is_eq(({ as_weak_3(2, 2,) }))));
    assert!((libcc2rs::is_gt(({ as_partial_4(3, 2,) }))));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(({ as_partial_4(2, 2) }));
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::partial_ordering_equivalent().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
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
    ({ test_5() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
