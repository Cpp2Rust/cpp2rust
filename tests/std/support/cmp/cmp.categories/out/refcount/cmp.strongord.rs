extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn less_than_zero_0(o: libcc2rs::StrongOrdering) -> i32 {
    let o: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(o));
    return ((libcc2rs::is_lt(({ (*o.borrow()) }))) as i32);
}
pub fn test_1() {
    let o: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
        std::cmp::Ord::cmp(&(1), &(2)),
    )));
    let mut a: i32 = ((libcc2rs::is_lt(({ (*o.borrow()) }))) as i32);
    assert!((a == 1));
    assert!((({ less_than_zero_0({ (*o.borrow()) },) }) == 1));
    assert!((((libcc2rs::is_lt(({ (*o.borrow()) }))) as i32) == 1));
    let mut d: i64 = ((libcc2rs::is_gt(({ (*o.borrow()) }))) as i64);
    assert!((d == 0_i64));
}
pub fn test_2() {
    let less: Value<libcc2rs::PartialOrdering> =
        Rc::new(RefCell::new(libcc2rs::PartialOrdering::from(
            ({
                (*(libcc2rs::strong_ordering_less().bind_lvalue_const())
                    .as_pointer()
                    .upgrade()
                    .deref())
            }),
        )));
    let equal: Value<libcc2rs::PartialOrdering> =
        Rc::new(RefCell::new(libcc2rs::PartialOrdering::from(
            ({
                (*(libcc2rs::strong_ordering_equal().bind_lvalue_const())
                    .as_pointer()
                    .upgrade()
                    .deref())
            }),
        )));
    let greater: Value<libcc2rs::PartialOrdering> =
        Rc::new(RefCell::new(libcc2rs::PartialOrdering::from(
            ({
                (*(libcc2rs::strong_ordering_greater().bind_lvalue_const())
                    .as_pointer()
                    .upgrade()
                    .deref())
            }),
        )));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(({ (*less.borrow()) }));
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
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(({ (*equal.borrow()) }));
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
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(({ (*greater.borrow()) }));
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::partial_ordering_greater().bind_lvalue_const())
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
pub fn test_3() {
    let less: Value<libcc2rs::WeakOrdering> = Rc::new(RefCell::new(libcc2rs::WeakOrdering::from(
        ({
            (*(libcc2rs::strong_ordering_less().bind_lvalue_const())
                .as_pointer()
                .upgrade()
                .deref())
        }),
    )));
    let equal: Value<libcc2rs::WeakOrdering> = Rc::new(RefCell::new(libcc2rs::WeakOrdering::from(
        ({
            (*(libcc2rs::strong_ordering_equal().bind_lvalue_const())
                .as_pointer()
                .upgrade()
                .deref())
        }),
    )));
    let greater: Value<libcc2rs::WeakOrdering> =
        Rc::new(RefCell::new(libcc2rs::WeakOrdering::from(
            ({
                (*(libcc2rs::strong_ordering_greater().bind_lvalue_const())
                    .as_pointer()
                    .upgrade()
                    .deref())
            }),
        )));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(({ (*less.borrow()) }));
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::weak_ordering_less().bind_lvalue_const())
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
            let __a = libcc2rs::PartialOrdering::from(({ (*equal.borrow()) }));
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::weak_ordering_equivalent().bind_lvalue_const())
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
            let __a = libcc2rs::PartialOrdering::from(({ (*greater.borrow()) }));
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::weak_ordering_greater().bind_lvalue_const())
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
pub fn test_4() {
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::strong_ordering_equal().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::strong_ordering_equivalent().bind_lvalue_const())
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
        (((libcc2rs::strong_ordering_equal().bind_lvalue_const()).as_pointer())
            != ((libcc2rs::strong_ordering_equivalent().bind_lvalue_const()).as_pointer()))
    );
    assert!(
        (!({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::strong_ordering_less().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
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
        }))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    ({ test_4() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
